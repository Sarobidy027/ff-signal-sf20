// ============================================================
// ff-signal-sf1 — Auth Endpoints
// ============================================================

import { Router, Request, Response } from 'express';
import { generateToken, comparePassword, hashPassword } from '../../core/security';
import { rateLimiter } from '../rate_limiter';
import { logger } from '../../utils/logger';

const router = Router();

// Mock user store (à remplacer par une vraie DB)
const users: Map < string, { email: string;passwordHash: string } > = new Map();

router.post('/auth/login', rateLimiter, async (req: Request, res: Response) => {
  try {
    const { email, password } = req.body;
    
    if (!email || !password) {
      res.status(400).json({ error: 'Email et mot de passe requis' });
      return;
    }
    
    const user = users.get(email);
    if (!user) {
      res.status(401).json({ error: 'Identifiants invalides' });
      return;
    }
    
    const valid = await comparePassword(password, user.passwordHash);
    if (!valid) {
      res.status(401).json({ error: 'Identifiants invalides' });
      return;
    }
    
    const token = generateToken({ userId: email, email });
    res.json({ token, email });
  } catch (error: any) {
    logger.error('Login error:', error.message);
    res.status(500).json({ error: 'Erreur serveur' });
  }
});

router.post('/auth/register', rateLimiter, async (req: Request, res: Response) => {
  try {
    const { email, password } = req.body;
    
    if (!email || !password) {
      res.status(400).json({ error: 'Email et mot de passe requis' });
      return;
    }
    
    if (users.has(email)) {
      res.status(409).json({ error: 'Utilisateur déjà existant' });
      return;
    }
    
    const passwordHash = await hashPassword(password);
    users.set(email, { email, passwordHash });
    
    const token = generateToken({ userId: email, email });
    logger.info(`Nouvel utilisateur: ${email}`);
    res.status(201).json({ token, email });
  } catch (error: any) {
    logger.error('Register error:', error.message);
    res.status(500).json({ error: 'Erreur serveur' });
  }
});

export default router;