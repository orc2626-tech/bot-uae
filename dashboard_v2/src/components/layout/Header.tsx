import { useAppState } from '../../hooks/useAppState';
import { Badge } from '../common/Badge';
import { Wifi, WifiOff, Clock, AlertTriangle } from 'lucide-react';
import { formatTimestamp } from '../../utils/formatters';

export function Header() {
  const { data, isLoading, isError } = useAppState();
  const runtime = data?.runtime;
  const diagnostics = data?.diagnostics;

  const getConnectionStatus = () => {
    if (isLoading) return { icon: Clock, text: 'Connecting...', color: 'text-warning' };
    if (isError) return { icon: WifiOff, text: 'Disconnected', color: 'text-loss' };
    if (diagnostics?.market_ws_connected) {
      return { icon: Wifi, text: 'Connected', color: 'text-profit' };
    }
    return { icon: WifiOff, text: 'WS Disconnected', color: 'text-warning' };
  };

  const status = getConnectionStatus();
  const StatusIcon = status.icon;

  return (
    <header className="sticky top-0 z-30 bg-surface-dark/95 backdrop-blur border-b border-gray-700/50">
      <div className="flex items-center justify-between px-6 py-3">
        <div className="flex items-center gap-4">
          <div className="flex items-center gap-2">
            <StatusIcon className={`w-4 h-4 ${status.color}`} />
            <span className={`text-sm ${status.color}`}>{status.text}</span>
          </div>

          {diagnostics?.server_time_utc && (
            <span className="text-xs text-gray-500">
              Server: {diagnostics.server_time_utc}
            </span>
          )}
        </div>

        <div className="flex items-center gap-3">
          {runtime?.kill_switch && (
            <Badge variant="danger" dot pulse>
              KILL SWITCH
            </Badge>
          )}

          {runtime?.paused && (
            <Badge variant="warning" dot>
              PAUSED
            </Badge>
          )}

          {runtime?.dry_run ? (
            <Badge variant="info" dot>
              DRY RUN
            </Badge>
          ) : runtime?.live_allowed ? (
            <Badge variant="danger" dot pulse>
              LIVE
            </Badge>
          ) : (
            <Badge variant="warning" dot>
              <AlertTriangle className="w-3 h-3 mr-1" />
              NOT ARMED
            </Badge>
          )}

          {runtime && (
            <div className="text-xs text-gray-400 border-l border-gray-700 pl-3 ml-1">
              <span className="text-gray-500">Trades:</span>{' '}
              <span className="text-gray-200">{runtime.trades_today}</span>
              <span className="text-gray-600">/</span>
              <span className="text-gray-400">{runtime.max_trades_per_day}</span>
            </div>
          )}

          {diagnostics?.last_market_tick_ms && (
            <div className="text-xs text-gray-500">
              Last tick: {formatTimestamp(diagnostics.last_market_tick_ms)}
            </div>
          )}
        </div>
      </div>
    </header>
  );
}
