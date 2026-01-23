import { useAppState } from '../hooks/useAppState';
import { LoadingPage } from '../components/common/Loading';
import { Card } from '../components/common/Card';
import { Badge } from '../components/common/Badge';
import { CircuitBreakerCard, ExposureTable } from '../components/risk';
import { formatUSD } from '../utils/formatters';
import { Shield, AlertTriangle, Clock, Zap, Activity } from 'lucide-react';
import clsx from 'clsx';

export function RiskMonitor() {
  const { data, isLoading, isError } = useAppState();

  if (isLoading) {
    return <LoadingPage />;
  }

  if (isError || !data) {
    return (
      <div className="flex items-center justify-center min-h-96">
        <div className="text-center">
          <p className="text-loss text-lg">Failed to connect to backend</p>
          <p className="text-gray-500 text-sm mt-2">Make sure the Rust backend is running on port 8080</p>
        </div>
      </div>
    );
  }

  const { runtime, exposure_summary } = data;

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-bold text-gray-100">Risk Monitor</h1>
        <p className="text-gray-400 text-sm mt-1">
          Circuit breakers, exposure limits, and safety controls
        </p>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
        <RiskStatCard
          title="Kill Switch"
          value={runtime.kill_switch ? 'ACTIVE' : 'OFF'}
          status={runtime.kill_switch ? 'danger' : 'ok'}
          icon={Shield}
        />
        <RiskStatCard
          title="Trading Status"
          value={runtime.paused ? 'PAUSED' : 'ACTIVE'}
          status={runtime.paused ? 'warning' : 'ok'}
          icon={Activity}
        />
        <RiskStatCard
          title="Mode"
          value={runtime.dry_run ? 'DRY RUN' : 'LIVE'}
          status={runtime.dry_run ? 'info' : 'danger'}
          icon={Zap}
        />
        <RiskStatCard
          title="Live Armed"
          value={runtime.live_allowed ? 'YES' : 'NO'}
          status={runtime.live_allowed ? 'danger' : 'ok'}
          icon={AlertTriangle}
        />
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        <Card title="Circuit Breakers" subtitle="Safety controls">
          <div className="space-y-3">
            <CircuitBreakerCard
              name="Kill Switch"
              description="Emergency stop - halts all trading immediately"
              status={runtime.kill_switch ? 'triggered' : 'ok'}
            />
            <CircuitBreakerCard
              name="Pause Control"
              description="Temporarily pause new entries"
              status={runtime.paused ? 'triggered' : 'ok'}
            />
            <CircuitBreakerCard
              name="Daily Trade Limit"
              description="Maximum trades per day"
              status={
                runtime.trades_today >= runtime.max_trades_per_day ? 'triggered' :
                runtime.trades_today >= runtime.max_trades_per_day * 0.8 ? 'warning' : 'ok'
              }
              currentValue={runtime.trades_today}
              limitValue={runtime.max_trades_per_day}
            />
            <CircuitBreakerCard
              name="Position Limit"
              description="Maximum concurrent positions"
              status={
                exposure_summary.exposures >= exposure_summary.max_open_positions ? 'triggered' :
                exposure_summary.exposures >= exposure_summary.max_open_positions * 0.8 ? 'warning' : 'ok'
              }
              currentValue={exposure_summary.exposures}
              limitValue={exposure_summary.max_open_positions}
            />
          </div>
        </Card>

        <ExposureTable />
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        <Card title="Entry Cooldown" subtitle="Time between entries">
          <div className="space-y-4">
            <div className="flex items-center justify-between">
              <span className="text-gray-400">Minimum Seconds</span>
              <span className="text-xl font-bold text-gray-100">
                {runtime.min_seconds_between_entries}s
              </span>
            </div>
            <div className="bg-gray-800/50 rounded-lg p-4">
              <div className="flex items-center gap-3">
                <Clock className="w-5 h-5 text-primary-400" />
                <div>
                  <p className="text-sm text-gray-300">
                    New entries are blocked for {runtime.min_seconds_between_entries} seconds 
                    after each trade to prevent overtrading.
                  </p>
                </div>
              </div>
            </div>
          </div>
        </Card>

        <Card title="Holding Awareness" subtitle="Manual position detection">
          <div className="space-y-4">
            <div className="flex items-center justify-between">
              <span className="text-gray-400">Detection</span>
              <Badge variant={runtime.holding_awareness_enabled ? 'success' : 'neutral'}>
                {runtime.holding_awareness_enabled ? 'ENABLED' : 'DISABLED'}
              </Badge>
            </div>
            <div className="flex items-center justify-between">
              <span className="text-gray-400">Policy</span>
              <Badge variant={runtime.holding_policy === 'block' ? 'warning' : 'info'}>
                {runtime.holding_policy?.toUpperCase() || 'WARN'}
              </Badge>
            </div>
            <div className="flex items-center justify-between">
              <span className="text-gray-400">Min Value</span>
              <span className="text-gray-100">{formatUSD(runtime.holding_min_usdt_value)}</span>
            </div>
            <div className="bg-gray-800/50 rounded-lg p-4">
              <p className="text-sm text-gray-400">
                {runtime.holding_policy === 'block'
                  ? 'Manual holdings count toward exposure limit and may block new entries.'
                  : 'Manual holdings are tracked but do not block new entries.'}
              </p>
            </div>
          </div>
        </Card>
      </div>

      <Card title="Live Trading Gates" subtitle="Requirements for live trading">
        <div className="space-y-4">
          <div className="bg-gray-800/50 rounded-lg p-4">
            <h4 className="text-sm font-medium text-gray-300 mb-3">Required Environment Variables</h4>
            <div className="space-y-2">
              <GateRow
                name="AURORA_LIVE_OK"
                description="Must be set to 'YES'"
                status={runtime.live_allowed ? 'pass' : 'fail'}
              />
              <GateRow
                name="AURORA_LIVE"
                description="Must be set to 'YES'"
                status={runtime.live_allowed ? 'pass' : 'fail'}
              />
            </div>
          </div>

          <div className="bg-gray-800/50 rounded-lg p-4">
            <h4 className="text-sm font-medium text-gray-300 mb-3">Runtime Requirements</h4>
            <div className="space-y-2">
              <GateRow
                name="dry_run"
                description="Must be set to false"
                status={!runtime.dry_run ? 'pass' : 'fail'}
              />
              <GateRow
                name="live_trading_enabled"
                description="Must be explicitly armed"
                status={runtime.live_allowed ? 'pass' : 'fail'}
              />
            </div>
          </div>

          {runtime.live_allowed_reason && (
            <div className={clsx(
              'rounded-lg p-4 border',
              runtime.live_allowed
                ? 'bg-loss/10 border-loss/30'
                : 'bg-gray-800/50 border-gray-700/50'
            )}>
              <div className="flex items-start gap-3">
                <Shield className={clsx(
                  'w-5 h-5 mt-0.5',
                  runtime.live_allowed ? 'text-loss' : 'text-gray-400'
                )} />
                <div>
                  <h4 className="text-sm font-medium text-gray-300">Current Status</h4>
                  <p className="text-sm text-gray-400 mt-1">{runtime.live_allowed_reason}</p>
                </div>
              </div>
            </div>
          )}

          <div className="bg-warning/10 border border-warning/30 rounded-lg p-4">
            <div className="flex items-start gap-3">
              <AlertTriangle className="w-5 h-5 text-warning mt-0.5" />
              <div>
                <h4 className="text-sm font-medium text-warning">Safety Notice</h4>
                <p className="text-sm text-gray-400 mt-1">
                  Live trading requires explicit user approval. The bot defaults to DRY_RUN mode 
                  and will not execute real trades unless all gates are satisfied and the user 
                  explicitly enables live trading.
                </p>
              </div>
            </div>
          </div>
        </div>
      </Card>
    </div>
  );
}

interface RiskStatCardProps {
  title: string;
  value: string;
  status: 'ok' | 'warning' | 'danger' | 'info';
  icon: React.ElementType;
}

function RiskStatCard({ title, value, status, icon: Icon }: RiskStatCardProps) {
  const getColors = () => {
    switch (status) {
      case 'ok':
        return 'border-profit/30 bg-profit/5 text-profit';
      case 'warning':
        return 'border-warning/30 bg-warning/5 text-warning';
      case 'danger':
        return 'border-loss/30 bg-loss/5 text-loss';
      case 'info':
        return 'border-primary-500/30 bg-primary-500/5 text-primary-400';
    }
  };

  return (
    <div className={clsx(
      'rounded-lg border p-4',
      getColors()
    )}>
      <div className="flex items-center justify-between mb-2">
        <span className="text-xs text-gray-400 uppercase tracking-wider">{title}</span>
        <Icon className="w-4 h-4" />
      </div>
      <div className="text-xl font-bold">{value}</div>
    </div>
  );
}

interface GateRowProps {
  name: string;
  description: string;
  status: 'pass' | 'fail';
}

function GateRow({ name, description, status }: GateRowProps) {
  return (
    <div className="flex items-center justify-between">
      <div>
        <span className="text-sm font-mono text-gray-300">{name}</span>
        <p className="text-xs text-gray-500">{description}</p>
      </div>
      <Badge variant={status === 'pass' ? 'success' : 'neutral'} size="sm">
        {status === 'pass' ? 'PASS' : 'FAIL'}
      </Badge>
    </div>
  );
}
