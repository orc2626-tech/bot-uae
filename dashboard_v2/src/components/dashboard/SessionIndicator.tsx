import { useEffect, useState } from 'react';
import { Clock, Globe } from 'lucide-react';
import { Card } from '../common/Card';
import { getCurrentSession, getSessionColor, getSessionBgColor, getAllSessions } from '../../utils/sessions';
import type { SessionInfo, TradingSession } from '../../types';
import clsx from 'clsx';

export function SessionIndicator() {
  const [sessionInfo, setSessionInfo] = useState<SessionInfo>(getCurrentSession());

  useEffect(() => {
    const interval = setInterval(() => {
      setSessionInfo(getCurrentSession());
    }, 60000);
    return () => clearInterval(interval);
  }, []);

  const formatMinutes = (minutes: number) => {
    const hours = Math.floor(minutes / 60);
    const mins = minutes % 60;
    if (hours > 0) {
      return `${hours}h ${mins}m`;
    }
    return `${mins}m`;
  };

  return (
    <Card title="Trading Sessions" subtitle="UTC Time Zones">
      <div className="space-y-4">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2">
            <Globe className={clsx('w-5 h-5', getSessionColor(sessionInfo.current))} />
            <span className={clsx('font-medium', getSessionColor(sessionInfo.current))}>
              {sessionInfo.name}
            </span>
          </div>
          <div className="flex items-center gap-1 text-xs text-gray-400">
            <Clock className="w-3 h-3" />
            <span>Next: {formatMinutes(sessionInfo.minutesUntilNext)}</span>
          </div>
        </div>

        <div className="space-y-2">
          {getAllSessions().map(({ session, def }) => (
            <SessionBar
              key={session}
              session={session}
              name={def.name}
              startHour={def.startHour}
              endHour={def.endHour}
              isActive={sessionInfo.current === session}
            />
          ))}
        </div>

        <div className="pt-2 border-t border-gray-700/50">
          <div className="flex items-center justify-between text-xs">
            <span className="text-gray-500">Current UTC</span>
            <span className="text-gray-300 font-mono">
              {new Date().toISOString().slice(11, 19)}
            </span>
          </div>
        </div>
      </div>
    </Card>
  );
}

interface SessionBarProps {
  session: TradingSession;
  name: string;
  startHour: number;
  endHour: number;
  isActive: boolean;
}

function SessionBar({ session, name, startHour, endHour, isActive }: SessionBarProps) {
  const width = ((endHour - startHour + 24) % 24 || 24) / 24 * 100;
  const left = (startHour / 24) * 100;

  return (
    <div className="relative">
      <div className="flex items-center justify-between text-xs mb-1">
        <span className={clsx(
          'font-medium',
          isActive ? getSessionColor(session) : 'text-gray-500'
        )}>
          {name}
        </span>
        <span className="text-gray-600">
          {String(startHour).padStart(2, '0')}:00 - {String(endHour).padStart(2, '0')}:00
        </span>
      </div>
      <div className="h-2 bg-gray-800 rounded-full overflow-hidden relative">
        <div
          className={clsx(
            'absolute h-full rounded-full transition-all',
            isActive ? getSessionBgColor(session) : 'bg-gray-700/50',
            isActive && 'animate-pulse'
          )}
          style={{ left: `${left}%`, width: `${width}%` }}
        />
        <div
          className="absolute h-full w-0.5 bg-primary-500"
          style={{ left: `${(new Date().getUTCHours() / 24) * 100}%` }}
        />
      </div>
    </div>
  );
}
