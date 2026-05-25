// ============================================================
// ff-signal-sf1 — Point d'entrée du module natif NAPI
// ============================================================

const { existsSync } = require('fs');
const { join } = require('path');

let nativeBinding = null;
let loadError = null;

function loadBinding() {
  if (nativeBinding) return nativeBinding;
  
  // Chemins possibles pour le fichier .so compilé par Rust/NAPI
  const candidates = [
    // Emplacement principal après build Docker
    join(__dirname, '..', 'dist', 'libff_signal_sf1.so'),
    join(__dirname, '..', 'dist', 'ff_signal_sf1.node'),
    // Fallback dans native/
    join(__dirname, 'libff_signal_sf1.so'),
    join(__dirname, 'ff_signal_sf1.node'),
    // Rust target/
    join(__dirname, 'target', 'release', 'libff_signal_sf1.so'),
  ];
  
  for (const candidate of candidates) {
    if (existsSync(candidate)) {
      try {
        // Utiliser process.dlopen pour les .so natifs
        if (candidate.endsWith('.so')) {
          const module = { exports: {} };
          process.dlopen(module, candidate);
          nativeBinding = module.exports;
          console.log('🦀 Module natif chargé (dlopen):', candidate);
          return nativeBinding;
        }
        // require() pour les .node
        if (candidate.endsWith('.node')) {
          nativeBinding = require(candidate);
          console.log('🦀 Module natif chargé (require):', candidate);
          return nativeBinding;
        }
      } catch (e) {
        loadError = e;
        console.warn('⚠️  Échec chargement depuis:', candidate, '-', e.message);
      }
    }
  }
  
  console.warn('⚠️  Module natif non trouvé. Chemins essayés:');
  candidates.forEach(c => console.warn('   -', c));
  
  throw new Error(
    `Impossible de charger le module natif.\n` +
    `Erreur: ${loadError?.message || 'Module non trouvé'}`
  );
}

// Proxy paresseux
module.exports = new Proxy({}, {
  get(_, prop) {
    try {
      const binding = loadBinding();
      return binding[prop];
    } catch (e) {
      // Fallback silencieux si module non disponible
      return undefined;
    }
  },
  has(_, prop) {
    try {
      const binding = loadBinding();
      return prop in binding;
    } catch {
      return false;
    }
  }
});