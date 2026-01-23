import { useAppState } from '../../hooks/useAppState';
import { Card } from '../common/Card';
import { Badge } from '../common/Badge';
import { formatTimeAgo, formatDuration } from '../../utils/formatters';
import { Server, Wifi, Clock, AlertCircle } from 'lucide-react';
import clsx from 'clsx';

export function DiagnosticsPanel() {
  const { data } = useAppState();
  const diagnostics = data?.diagnostics;

  if (!diagnostics) {
    return (
      <Card title="System Diagnostics">
        <div className="flex items-center justify-center py-8 text-gray-500">
          <AlertCircle className="w-5 h-5 mr-2" />
          <span>No diagnostics data available</span>
        </div>
      </Card>
    );
  }

  return (
    <Card title="System Diagnostics" subtitle="Backend health monitoring">
      <div className="space-y-4">
        <div className="grid grid-cols-2 gap-3">
          <DiagnosticItem
            icon={Server}
            label="Instance ID"
            value={diagnostics.instance_id || 'Unknown'}
            truncate
          />
          <DiagnosticItem
            icon={Clock}
            label="Start Time"
            value={diagnostics.start_time_utc || 'Unknown'}
          />
        </div>

        <div className="border-t border-gray-700/50 pt-4">
          <h4 className="text-xs font-medium text-gray-400 uppercase tracking-wider mb-3">
            Connection Status
          </h4>
          <div className="space-y-2">
            <ConnectionRow
              label="Market WebSocket"
              connected={diagnostics.market_ws_connected}
              reconnects={diagnostics.market_ws_reconnects}
              lastConnect={diagnostics.last_market_ws_connect_ms}
            />
            <div className="flex items-center justify-between text-sm">
              <span className="text-gray-400">Last Market Tick</span>
              <div className="flex items-center gap-2">
                <span className={clsx(
                  diagnostics.last_market_tick_age_ms < 5000 ? 'text-profit' :
                  diagnostics.last_market_tick_age_ms < 30000 ? 'text-warning' : 'text-loss'
                )}>
                  {formatDuration(diagnostics.last_market_tick_age_ms)} ago
                </span>
              </div>
            </div>
            <div className="flex items-center justify-between text-sm">
              <span className="text-gray-400">Last User Event</span>
              <span className="text-gray-300">
                {diagnostics.last_user_event_ms > 0
                  ? formatTimeAgo(diagnostics.last_user_event_ms)
                  : 'None'}
              </span>
            </div>
          </div>
        </div>

        <div className="border-t border-gray-700/50 pt-4">
          <h4 className="text-xs font-medium text-gray-400 uppercase tracking-wider mb-3">
            REST API
          </h4>
          <div className="space-y-2">
            <div className="flex items-center justify-between text-sm">
              <span className="text-gray-400">Time Offset</span>
              <span className={clsx(
                Math.abs(diagnostics.rest_time_offset_ms) < 1000 ? 'text-profit' :
                Math.abs(diagnostics.rest_time_offset_ms) < 5000 ? 'text-warning' : 'text-loss'
              )}>
                {diagnostics.rest_time_offset_ms}ms
              </span>
            </div>
            <div className="flex items-center justify-between text-sm">
              <span className="text-gray-400">Last Time Sync</span>
              <span className="text-gray-300">
                {diagnostics.rest_last_time_sync_ms > 0
                  ? formatTimeAgo(diagnostics.rest_last_time_sync_ms)
                  : 'Never'}
              </span>
            </div>
          </div>
        </div>

        <div className="border-t border-gray-700/50 pt-4">
          <h4 className="text-xs font-medium text-gray-400 uppercase tracking-wider mb-3">
            System Info
          </h4>
          <div className="space-y-2">
            <div className="flex items-center justify-between text-sm">
              <span className="text-gray-400">HTTP Address</span>
              <span className="text-gray-300 font-mono text-xs">
                {diagnostics.http_listen_addr || 'Unknown'}
              </span>
            </div>
            <div className="flex items-center justify-between text-sm">
              <span className="text-gray-400">Heartbeat Seq</span>
              <span className="text-gray-300">{diagnostics.heartbeat_seq}</span>
            </div>
            <div className="flex items-center justify-between text-sm">
              <span className="text-gray-400">Server Time</span>
              <span className="text-gray-300 font-mono text-xs">
                {diagnostics.server_time_utc || 'Unknown'}
              </span>
            </div>
          </div>
        </div>

        {diagnostics.last_market_ws_error && (
          <div className="bg-loss/10 border border-loss/30 rounded-lg p-3">
            <div className="flex items-center gap-2 text-loss mb-1">
              <AlertCircle className="w-4 h-4" />
              <span className="text-xs font-medium">Last WS Error</span>
            </div>
            <p className="text-xs text-gray-400 break-all">
              {diagnostics.last_market_ws_error}
            </p>
          </div>
        )}
      </div>
    </Card>
  );
}

interface DiagnosticItemProps {
  icon: React.ElementType;
  label: string;
  value: string;
  truncate?: boolean;
}

function DiagnosticItem({ icon: Icon, label, value, truncate }: DiagnosticItemProps) {
  return (
    <div className="bg-gray-800/50 rounded-lg p-3">
      <div className="flex items-center gap-2 mb-1">
        <Icon className="w-4 h-4 text-gray-400" />
        <span className="text-xs text-gray-400">{label}</span>
      </div>
      <p className={clsx(
        'text-sm text-gray-200',
        truncate && 'truncate'
      )} title={value}>
        {value}
      </p>
    </div>
  );
}

interface ConnectionRowProps {
  label: string;
  connected: boolean;
  reconnects: number;
  lastConnect: number;
}

function ConnectionRow({ label, connected, reconnects }: ConnectionRowProps) {
  return (
    <div className="flex items-center justify-between">
      <div className="flex items-center gap-2">
        <Wifi className={clsx('w-4 h-4', connected ? 'text-profit' : 'text-loss')} />
        <span className="text-sm text-gray-400">{label}</span>
      </div>
      <div className="flex items-center gap-2">
        <Badge variant={connected ? 'success' : 'danger'} size="sm">
          {connected ? 'Connected' : 'Disconnected'}
        </Badge>
        {reconnects > 0 && (
          <span className="text-xs text-gray-500">({reconnects} reconnects)</span>
        )}
      </div>
    </div>
  );
}
