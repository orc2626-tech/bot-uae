import { AlertTriangle, Shield, Activity } from 'lucide-react';
import { Card } from '../common/Card';
import { Badge } from '../common/Badge';
import { useAppState } from '../../hooks/useAppState';
import clsx from 'clsx';

export function RiskMeter() {
  const { data } = useAppState();
  const runtime = data?.runtime;
  const exposure = data?.exposure_summary;

  const exposurePercent = exposure
    ? (exposure.exposures / exposure.max_open_positions) * 100
    : 0;

  const tradesPercent = runtime
    ? (runtime.trades_today / runtime.max_trades_per_day) * 100
    : 0;

  const getExposureColor = () => {
    if (exposurePercent >= 100) return 'text-loss';
    if (exposurePercent >= 75) return 'text-warning';
    return 'text-profit';
  };

  const getTradesColor = () => {
    if (tradesPercent >= 100) return 'text-loss';
    if (tradesPercent >= 80) return 'text-warning';
    return 'text-profit';
  };

  return (
    <Card title="Risk Status" subtitle="Real-time risk monitoring">
      <div className="space-y-4">
        <div className="grid grid-cols-2 gap-3">
          <RiskIndicator
            icon={Shield}
            label="Exposure"
            value={`${exposure?.exposures ?? 0}/${exposure?.max_open_positions ?? 1}`}
            percent={exposurePercent}
            colorClass={getExposureColor()}
          />
          <RiskIndicator
            icon={Activity}
            label="Trades Today"
            value={`${runtime?.trades_today ?? 0}/${runtime?.max_trades_per_day ?? 15}`}
            percent={tradesPercent}
            colorClass={getTradesColor()}
          />
        </div>

        <div className="space-y-2">
          <h4 className="text-xs font-medium text-gray-400 uppercase tracking-wider">
            Circuit Breakers
          </h4>
          <div className="grid grid-cols-2 gap-2">
            <CircuitBreaker
              label="Kill Switch"
              active={runtime?.kill_switch ?? false}
              variant="danger"
            />
            <CircuitBreaker
              label="Paused"
              active={runtime?.paused ?? false}
              variant="warning"
            />
            <CircuitBreaker
              label="Dry Run"
              active={runtime?.dry_run ?? true}
              variant="info"
            />
            <CircuitBreaker
              label="Live Armed"
              active={runtime?.live_allowed ?? false}
              variant="success"
            />
          </div>
        </div>

        {runtime?.live_allowed_reason && (
          <div className="pt-2 border-t border-gray-700/50">
            <div className="flex items-start gap-2 text-xs">
              <AlertTriangle className="w-3 h-3 text-warning mt-0.5 flex-shrink-0" />
              <span className="text-gray-400">{runtime.live_allowed_reason}</span>
            </div>
          </div>
        )}

        <div className="pt-2 border-t border-gray-700/50">
          <div className="flex items-center justify-between text-xs">
            <span className="text-gray-500">Holding Policy</span>
            <Badge variant={runtime?.holding_policy === 'block' ? 'warning' : 'neutral'} size="sm">
              {runtime?.holding_policy?.toUpperCase() ?? 'WARN'}
            </Badge>
          </div>
        </div>
      </div>
    </Card>
  );
}

interface RiskIndicatorProps {
  icon: React.ElementType;
  label: string;
  value: string;
  percent: number;
  colorClass: string;
}

function RiskIndicator({ icon: Icon, label, value, percent, colorClass }: RiskIndicatorProps) {
  return (
    <div className="bg-gray-800/50 rounded-lg p-3">
      <div className="flex items-center gap-2 mb-2">
        <Icon className={clsx('w-4 h-4', colorClass)} />
        <span className="text-xs text-gray-400">{label}</span>
      </div>
      <div className={clsx('text-lg font-semibold', colorClass)}>{value}</div>
      <div className="mt-2 h-1.5 bg-gray-700 rounded-full overflow-hidden">
        <div
          className={clsx(
            'h-full rounded-full transition-all',
            percent >= 100 ? 'bg-loss' : percent >= 75 ? 'bg-warning' : 'bg-profit'
          )}
          style={{ width: `${Math.min(percent, 100)}%` }}
        />
      </div>
    </div>
  );
}

interface CircuitBreakerProps {
  label: string;
  active: boolean;
  variant: 'danger' | 'warning' | 'info' | 'success';
}

function CircuitBreaker({ label, active, variant }: CircuitBreakerProps) {
  const colors = {
    danger: active ? 'bg-loss/20 border-loss/30 text-loss' : 'bg-gray-800/50 border-gray-700 text-gray-500',
    warning: active ? 'bg-warning/20 border-warning/30 text-warning' : 'bg-gray-800/50 border-gray-700 text-gray-500',
    info: active ? 'bg-primary-500/20 border-primary-500/30 text-primary-400' : 'bg-gray-800/50 border-gray-700 text-gray-500',
    success: active ? 'bg-profit/20 border-profit/30 text-profit' : 'bg-gray-800/50 border-gray-700 text-gray-500',
  };

  return (
    <div className={clsx('px-3 py-2 rounded-lg border text-xs font-medium', colors[variant])}>
      <div className="flex items-center gap-2">
        <div className={clsx(
          'w-2 h-2 rounded-full',
          active ? (variant === 'danger' ? 'bg-loss' : variant === 'warning' ? 'bg-warning' : variant === 'info' ? 'bg-primary-400' : 'bg-profit') : 'bg-gray-600'
        )} />
        {label}
      </div>
    </div>
  );
}
