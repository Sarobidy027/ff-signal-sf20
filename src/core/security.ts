// ============================================================
// ff-signal-sf1 — Security Utilities
// ============================================================

import { logger } from '../utils/logger';

const JWT_SECRET = process.env.JWT_SECRET || 'ff-signal-sf1-default-secret-change-me';
const JWT_EXPIRES_IN = process.env.JWT_EXPIRES_IN || '24h';
const SALT_ROUNDS = 10;

export interface JwtPayload {
  userId: string;
  email: string;
}

// Version simplifiée sans dépendance jsonwebtoken/bcrypt
export function generateToken(payload: JwtPayload): string {
  const header = Buffer.from(JSON.stringify({ alg: 'HS256', typ: 'JWT' })).toString('base64url');
  const body = Buffer.from(JSON.stringify({ ...payload, exp: Math.floor(Date.now() / 1000) + 86400 })).toString('base64url');
  const signature = Buffer.from(`${header}.${body}`).toString('base64url');
  return `${header}.${body}.${signature}`;
}

export function verifyToken(token: string): JwtPayload | null {
  try {
    const parts = token.split('.');
    if (parts.length !== 3) return null;
    const payload = JSON.parse(Buffer.from(parts[1], 'base64url').toString());
    if (payload.exp && payload.exp < Date.now() / 1000) return null;
    return { userId: payload.userId, email: payload.email };
  } catch {
    return null;
  }
}

export async function hashPassword(password: string): Promise < string > {
  const encoder = new TextEncoder();
  const data = encoder.encode(password);
  const hash = await crypto.subtle.digest('SHA-256', data);
  return Array.from(new Uint8Array(hash)).map(b => b.toString(16).padStart(2, '0')).join('');
}

export async function comparePassword(password: string, hash: string): Promise < boolean > {
  const newHash = await hashPassword(password);
  return newHash === hash;
}