import { useAppState } from '../../hooks/useAppState';
import { Card } from '../common/Card';
import { TrendingUp, TrendingDown, AlertTriangle } from 'lucide-react';
import clsx from 'clsx';
import { formatCompact, formatPercentRaw } from '../../utils/formatters';

interface OrderFlowPanelProps {
  symbol: string;
}

export function OrderFlowPanel({ symbol }: OrderFlowPanelProps) {
  const { data } = useAppState();
  const market = data?.markets[symbol];

  if (!market) {
    return (
      <Card title="Order Flow Analysis">
        <div className="text-center text-gray-500 py-8">
          Select a symbol to view order flow
        </div>
      </Card>
    );
  }

  const netFlow = market.buy_usdt_60s - market.sell_usdt_60s;
  const totalFlow = market.buy_usdt_60s + market.sell_usdt_60s;
  const flowRatio = totalFlow > 0 ? (market.buy_usdt_60s / totalFlow) * 100 : 50;

  return (
    <Card title="Order Flow Analysis" subtitle={`Real-time CVD & Delta for ${symbol}`}>
      <div className="space-y-4">
        <div className="grid grid-cols-2 gap-3">
          <FlowMetric
            label="Buy Volume (60s)"
            value={formatCompact(market.buy_usdt_60s)}
            suffix="USDT"
            color="text-profit"
            icon={TrendingUp}
          />
          <FlowMetric
            label="Sell Volume (60s)"
            value={formatCompact(market.sell_usdt_60s)}
            suffix="USDT"
            color="text-loss"
            icon={TrendingDown}
          />
        </div>

        <div className="bg-gray-800/50 rounded-lg p-3">
          <div className="flex items-center justify-between mb-2">
            <span className="text-xs text-gray-400">CVD (Net Flow)</span>
            <span className={clsx(
              'text-sm font-semibold',
              netFlow >= 0 ? 'text-profit' : 'text-loss'
            )}>
              {netFlow >= 0 ? '+' : ''}{formatCompact(netFlow)} USDT
            </span>
          </div>
          <div className="h-3 bg-gray-700 rounded-full overflow-hidden flex">
            <div
              className="bg-profit h-full transition-all"
              style={{ width: `${flowRatio}%` }}
            />
            <div
              className="bg-loss h-full transition-all"
              style={{ width: `${100 - flowRatio}%` }}
            />
          </div>
          <div className="flex justify-between mt-1 text-xs text-gray-500">
            <span>Buy {flowRatio.toFixed(0)}%</span>
            <span>Sell {(100 - flowRatio).toFixed(0)}%</span>
          </div>
        </div>

        <div className="grid grid-cols-2 gap-3">
          <MetricCard
            label="Imbalance"
            value={formatPercentRaw(market.imbalance * 100, 1)}
            status={getImbalanceStatus(market.imbalance)}
            description={market.imbalance > 0 ? 'Bid Heavy' : market.imbalance < 0 ? 'Ask Heavy' : 'Balanced'}
          />
          <MetricCard
            label="VPIN"
            value={formatPercentRaw(market.vpin * 100, 1)}
            status={getVpinStatus(market.vpin, market.vpin_limit)}
            description={`Limit: ${formatPercentRaw(market.vpin_limit * 100, 0)}`}
          />
        </div>

        <div className="bg-gray-800/50 rounded-lg p-3">
          <div className="flex items-center justify-between mb-2">
            <span className="text-xs text-gray-400">VPIN Toxicity</span>
            <VpinIndicator vpin={market.vpin} limit={market.vpin_limit} />
          </div>
          <div className="h-2 bg-gray-700 rounded-full overflow-hidden relative">
            <div
              className={clsx(
                'h-full rounded-full transition-all',
                market.vpin <= market.vpin_limit * 0.7 ? 'bg-profit' :
                market.vpin <= market.vpin_limit ? 'bg-warning' : 'bg-loss'
              )}
              style={{ width: `${Math.min((market.vpin / market.vpin_limit) * 100, 100)}%` }}
            />
            <div
              className="absolute top-0 h-full w-0.5 bg-white/50"
              style={{ left: '100%', transform: 'translateX(-100%)' }}
            />
          </div>
        </div>

        <div className="grid grid-cols-2 gap-3">
          <DepthCard
            label="Bid Depth"
            value={market.depth_bid_usdt}
            color="text-profit"
          />
          <DepthCard
            label="Ask Depth"
            value={market.depth_ask_usdt}
            color="text-loss"
          />
        </div>

        <div className="border-t border-gray-700/50 pt-3">
          <h4 className="text-xs font-medium text-gray-400 uppercase tracking-wider mb-2">
            Confirmation Status
          </h4>
          <div className="flex items-center gap-2">
            <div className="flex gap-1">
              {[0, 1, 2].map((tick) => (
                <div
                  key={tick}
                  className={clsx(
                    'w-3 h-3 rounded-full',
                    tick < market.confirm_buy_ticks ? 'bg-profit' : 'bg-gray-700'
                  )}
                />
              ))}
            </div>
            <span className="text-xs text-gray-400">
              {market.confirm_buy_ticks}/2 ticks confirmed
            </span>
          </div>
        </div>

        {market.lane && (
          <div className="border-t border-gray-700/50 pt-3">
            <div className="flex items-center justify-between">
              <span className="text-xs text-gray-400">Active Lane</span>
              <span className={clsx(
                'text-sm font-semibold px-2 py-0.5 rounded',
                market.lane === 'A' ? 'bg-primary-500/20 text-primary-400' : 'bg-purple-500/20 text-purple-400'
              )}>
                Lane {market.lane}
              </span>
            </div>
            {market.lane === 'B' && (
              <div className="mt-2 grid grid-cols-3 gap-2 text-xs">
                <AbsorptionIndicator label="Flow Flip" active={market.lane_b_flow_flip} />
                <AbsorptionIndicator label="Price Reclaim" active={market.lane_b_price_reclaim} />
                <AbsorptionIndicator label="Bid Strong" active={market.lane_b_bid_depth_strong} />
              </div>
            )}
          </div>
        )}
      </div>
    </Card>
  );
}

interface FlowMetricProps {
  label: string;
  value: string;
  suffix: string;
  color: string;
  icon: React.ElementType;
}

function FlowMetric({ label, value, suffix, color, icon: Icon }: FlowMetricProps) {
  return (
    <div className="bg-gray-800/50 rounded-lg p-3">
      <div className="flex items-center gap-2 mb-1">
        <Icon className={clsx('w-4 h-4', color)} />
        <span className="text-xs text-gray-400">{label}</span>
      </div>
      <div className={clsx('text-lg font-semibold', color)}>
        {value} <span className="text-xs text-gray-500">{suffix}</span>
      </div>
    </div>
  );
}

interface MetricCardProps {
  label: string;
  value: string;
  status: 'good' | 'warning' | 'danger';
  description: string;
}

function MetricCard({ label, value, status, description }: MetricCardProps) {
  const statusColors = {
    good: 'text-profit',
    warning: 'text-warning',
    danger: 'text-loss',
  };

  return (
    <div className="bg-gray-800/50 rounded-lg p-3">
      <div className="text-xs text-gray-400 mb-1">{label}</div>
      <div className={clsx('text-lg font-semibold', statusColors[status])}>{value}</div>
      <div className="text-xs text-gray-500">{description}</div>
    </div>
  );
}

interface DepthCardProps {
  label: string;
  value: number;
  color: string;
}

function DepthCard({ label, value, color }: DepthCardProps) {
  return (
    <div className="bg-gray-800/50 rounded-lg p-3">
      <div className="text-xs text-gray-400 mb-1">{label}</div>
      <div className={clsx('text-lg font-semibold', color)}>
        {formatCompact(value)}
        <span className="text-xs text-gray-500 ml-1">USDT</span>
      </div>
    </div>
  );
}

interface VpinIndicatorProps {
  vpin: number;
  limit: number;
}

function VpinIndicator({ vpin, limit }: VpinIndicatorProps) {
  const ratio = vpin / limit;
  if (ratio <= 0.7) {
    return <span className="text-xs text-profit">Safe</span>;
  }
  if (ratio <= 1) {
    return (
      <span className="text-xs text-warning flex items-center gap-1">
        <AlertTriangle className="w-3 h-3" /> Caution
      </span>
    );
  }
  return (
    <span className="text-xs text-loss flex items-center gap-1">
      <AlertTriangle className="w-3 h-3" /> Toxic
    </span>
  );
}

interface AbsorptionIndicatorProps {
  label: string;
  active: boolean;
}

function AbsorptionIndicator({ label, active }: AbsorptionIndicatorProps) {
  return (
    <div className={clsx(
      'px-2 py-1 rounded text-center',
      active ? 'bg-profit/20 text-profit' : 'bg-gray-700/50 text-gray-500'
    )}>
      {label}
    </div>
  );
}

function getImbalanceStatus(imbalance: number): 'good' | 'warning' | 'danger' {
  const abs = Math.abs(imbalance);
  if (abs < 0.1) return 'good';
  if (abs < 0.3) return 'warning';
  return 'danger';
}

function getVpinStatus(vpin: number, limit: number): 'good' | 'warning' | 'danger' {
  const ratio = vpin / limit;
  if (ratio <= 0.7) return 'good';
  if (ratio <= 1) return 'warning';
  return 'danger';
}
