import type { TradingSession, SessionInfo } from '../types';

interface SessionDefinition {
  name: string;
  startHour: number;
  endHour: number;
}

const SESSIONS: Record<TradingSession, SessionDefinition> = {
  asia: {
    name: 'Asia (Tokyo)',
    startHour: 0,
    endHour: 9,
  },
  london: {
    name: 'London',
    startHour: 8,
    endHour: 17,
  },
  newyork: {
    name: 'New York',
    startHour: 13,
    endHour: 22,
  },
  overlap: {
    name: 'London/NY Overlap',
    startHour: 13,
    endHour: 17,
  },
  off: {
    name: 'Off Hours',
    startHour: 22,
    endHour: 0,
  },
};

export function getCurrentSession(): SessionInfo {
  const now = new Date();
  const utcHour = now.getUTCHours();
  const utcMinutes = now.getUTCMinutes();

  let current: TradingSession = 'off';
  
  if (utcHour >= 13 && utcHour < 17) {
    current = 'overlap';
  } else if (utcHour >= 8 && utcHour < 17) {
    current = 'london';
  } else if (utcHour >= 13 && utcHour < 22) {
    current = 'newyork';
  } else if (utcHour >= 0 && utcHour < 9) {
    current = 'asia';
  }

  const sessionDef = SESSIONS[current];
  const nextSession = getNextSession(current, utcHour);
  const minutesUntilNext = calculateMinutesUntilNext(utcHour, utcMinutes, nextSession);

  return {
    current,
    name: sessionDef.name,
    startHour: sessionDef.startHour,
    endHour: sessionDef.endHour,
    nextSession,
    minutesUntilNext,
  };
}

function getNextSession(current: TradingSession, utcHour: number): TradingSession {
  if (current === 'asia' && utcHour < 8) return 'london';
  if (current === 'london' && utcHour < 13) return 'overlap';
  if (current === 'overlap') return 'newyork';
  if (current === 'newyork') return 'asia';
  if (current === 'off') return 'asia';
  return 'london';
}

function calculateMinutesUntilNext(utcHour: number, utcMinutes: number, nextSession: TradingSession): number {
  const nextStart = SESSIONS[nextSession].startHour;
  let hoursUntil = nextStart - utcHour;
  if (hoursUntil <= 0) hoursUntil += 24;
  return hoursUntil * 60 - utcMinutes;
}

export function getSessionColor(session: TradingSession): string {
  switch (session) {
    case 'asia':
      return 'text-yellow-400';
    case 'london':
      return 'text-blue-400';
    case 'newyork':
      return 'text-green-400';
    case 'overlap':
      return 'text-purple-400';
    default:
      return 'text-gray-400';
  }
}

export function getSessionBgColor(session: TradingSession): string {
  switch (session) {
    case 'asia':
      return 'bg-yellow-500/20';
    case 'london':
      return 'bg-blue-500/20';
    case 'newyork':
      return 'bg-green-500/20';
    case 'overlap':
      return 'bg-purple-500/20';
    default:
      return 'bg-gray-500/20';
  }
}

export function getAllSessions(): { session: TradingSession; def: SessionDefinition }[] {
  return [
    { session: 'asia', def: SESSIONS.asia },
    { session: 'london', def: SESSIONS.london },
    { session: 'overlap', def: SESSIONS.overlap },
    { session: 'newyork', def: SESSIONS.newyork },
  ];
}
