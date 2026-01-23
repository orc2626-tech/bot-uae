import { useState } from 'react';
import { useAppState } from '../hooks/useAppState';
import { LoadingPage } from '../components/common/Loading';
import { Card } from '../components/common/Card';
import { Badge } from '../components/common/Badge';
import { SymbolSelector } from '../components/live/SymbolSelector';
import { formatCompact, formatPercentRaw } from '../utils/formatters';
import { BarChart, Bar, XAxis, YAxis, Tooltip, ResponsiveContainer, Cell, ReferenceLine } from 'recharts';
import { TrendingUp, TrendingDown, Activity, Zap } from 'lucide-react';
import clsx from 'clsx';

export function OrderFlow() {
  const { data, isLoading, isError } = useAppState();
  const [selectedSymbol, setSelectedSymbol] = useState('BTCUSDT');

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

  const symbols = Object.keys(data.markets);
  if (symbols.length > 0 && !symbols.includes(selectedSymbol)) {
    setSelectedSymbol(symbols[0]);
  }

  const market = data.markets[selectedSymbol];

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-bold text-gray-100">Order Flow Analysis</h1>
        <p className="text-gray-400 text-sm mt-1">
          Real CVD/Delta, imbalance detection, and conservative confirmations
        </p>
      </div>

      <SymbolSelector
        selectedSymbol={selectedSymbol}
        onSelectSymbol={setSelectedSymbol}
      />

      {market && (
        <>
          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
            <FlowCard
              title="Net CVD (60s)"
              value={market.buy_usdt_60s - market.sell_usdt_60s}
              isPositive={market.buy_usdt_60s > market.sell_usdt_60s}
              icon={market.buy_usdt_60s > market.sell_usdt_60s ? TrendingUp : TrendingDown}
            />
            <FlowCard
              title="Imbalance"
              value={market.imbalance * 100}
              suffix="%"
              isPositive={market.imbalance > 0}
              description={market.imbalance > 0 ? 'Bid Heavy' : 'Ask Heavy'}
              icon={Activity}
            />
            <VpinCard
              vpin={market.vpin}
              limit={market.vpin_limit}
            />
            <ConfirmationCard
              ticks={market.confirm_buy_ticks}
              required={2}
            />
          </div>

          <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
            <Card title="Volume Delta" subtitle="Buy vs Sell pressure (60s)">
              <div className="h-64">
                <VolumeChart
                  buyVolume={market.buy_usdt_60s}
                  sellVolume={market.sell_usdt_60s}
                />
              </div>
            </Card>

            <Card title="Depth Imbalance" subtitle="Order book analysis">
              <div className="h-64">
                <DepthChart
                  bidDepth={market.depth_bid_usdt}
                  askDepth={market.depth_ask_usdt}
                  imbalance={market.imbalance}
                />
              </div>
            </Card>
          </div>

          <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
            <Card title="Lane B Absorption Signals" subtitle="Mean-reversion confirmation">
              <div className="space-y-4">
                <div className="flex items-center justify-between">
                  <span className="text-gray-400">Current Lane</span>
                  <Badge
                    variant={market.lane === 'A' ? 'info' : 'warning'}
                    size="md"
                  >
                    Lane {market.lane || 'A'}
                  </Badge>
                </div>

                <div className="grid grid-cols-3 gap-3">
                  <AbsorptionSignal
                    label="Flow Flip"
                    active={market.lane_b_flow_flip}
                    _description="Net flow changed direction"
                  />
                  <AbsorptionSignal
                    label="Price Reclaim"
                    active={market.lane_b_price_reclaim}
                    _description="Price reclaimed threshold"
                  />
                  <AbsorptionSignal
                    label="Bid Depth Strong"
                    active={market.lane_b_bid_depth_strong}
                    _description="Strong bid-side liquidity"
                  />
                </div>

                <div className="bg-gray-800/50 rounded-lg p-4">
                  <div className="flex items-center justify-between mb-2">
                    <span className="text-sm text-gray-400">Absorption Score</span>
                    <span className={clsx(
                      'text-lg font-bold',
                      market.lane_b_absorb_score >= 2 ? 'text-profit' : 'text-warning'
                    )}>
                      {market.lane_b_absorb_score}/3
                    </span>
                  </div>
                  <div className="flex gap-1">
                    {[0, 1, 2].map((i) => (
                      <div
                        key={i}
                        className={clsx(
                          'flex-1 h-2 rounded-full',
                          i < market.lane_b_absorb_score ? 'bg-profit' : 'bg-gray-700'
                        )}
                      />
                    ))}
                  </div>
                  <p className="text-xs text-gray-500 mt-2">
                    {market.lane_b_absorb_score >= 2
                      ? 'Absorption confirmed - Lane B entry possible'
                      : 'Waiting for more absorption signals'}
                  </p>
                </div>
              </div>
            </Card>

            <Card title="Flow Quality Gates" subtitle="Entry filter status">
              <div className="space-y-3">
                <QualityGate
                  name="VPIN Toxicity"
                  current={market.vpin}
                  limit={market.vpin_limit}
                  unit=""
                  inverse
                />
                <QualityGate
                  name="Bid Depth"
                  current={market.depth_bid_usdt}
                  limit={15000}
                  unit="USDT"
                />
                <QualityGate
                  name="Ask Depth"
                  current={market.depth_ask_usdt}
                  limit={15000}
                  unit="USDT"
                />
                <QualityGate
                  name="Spread"
                  current={market.spread_pct}
                  limit={0.07}
                  unit="%"
                  inverse
                />
              </div>
            </Card>
          </div>

          <Card title="Conservative Confirmation System" subtitle="Anti-fakeout protection">
            <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
              <div>
                <h4 className="text-sm font-medium text-gray-300 mb-3">How It Works</h4>
                <div className="space-y-2 text-sm text-gray-400">
                  <p>1. Signal must persist for multiple consecutive ticks (default: 2)</p>
                  <p>2. Each tick validates all entry conditions</p>
                  <p>3. Any condition failure resets the counter</p>
                  <p>4. Entry only triggers after N consecutive confirmations</p>
                </div>
              </div>
              <div>
                <h4 className="text-sm font-medium text-gray-300 mb-3">Current Status</h4>
                <div className="bg-gray-800/50 rounded-lg p-4">
                  <div className="flex items-center justify-between mb-3">
                    <span className="text-gray-400">Confirmation Ticks</span>
                    <div className="flex items-center gap-2">
                      {[0, 1].map((i) => (
                        <div
                          key={i}
                          className={clsx(
                            'w-4 h-4 rounded-full flex items-center justify-center',
                            i < market.confirm_buy_ticks ? 'bg-profit' : 'bg-gray-700'
                          )}
                        >
                          {i < market.confirm_buy_ticks && (
                            <Zap className="w-2.5 h-2.5 text-white" />
                          )}
                        </div>
                      ))}
                    </div>
                  </div>
                  <p className={clsx(
                    'text-sm',
                    market.confirm_buy_ticks >= 2 ? 'text-profit' : 'text-gray-500'
                  )}>
                    {market.confirm_buy_ticks >= 2
                      ? 'Signal confirmed - ready for entry'
                      : `Waiting for ${2 - market.confirm_buy_ticks} more tick(s)`}
                  </p>
                </div>
              </div>
            </div>
          </Card>
        </>
      )}
    </div>
  );
}

interface FlowCardProps {
  title: string;
  value: number;
  suffix?: string;
  isPositive: boolean;
  description?: string;
  icon: React.ElementType;
}

function FlowCard({ title, value, suffix = '', isPositive, description, icon: Icon }: FlowCardProps) {
  return (
    <div className="bg-surface-card rounded-lg border border-gray-700/50 p-4">
      <div className="flex items-center justify-between mb-2">
        <span className="text-xs text-gray-400 uppercase tracking-wider">{title}</span>
        <Icon className={clsx('w-4 h-4', isPositive ? 'text-profit' : 'text-loss')} />
      </div>
      <div className={clsx(
        'text-2xl font-bold',
        isPositive ? 'text-profit' : 'text-loss'
      )}>
        {isPositive ? '+' : ''}{suffix === '%' ? value.toFixed(2) : formatCompact(value)}{suffix}
      </div>
      {description && (
        <p className="text-xs text-gray-500 mt-1">{description}</p>
      )}
    </div>
  );
}

interface VpinCardProps {
  vpin: number;
  limit: number;
}

function VpinCard({ vpin, limit }: VpinCardProps) {
  const ratio = vpin / limit;
  const status = ratio <= 0.7 ? 'safe' : ratio <= 1 ? 'caution' : 'toxic';

  return (
    <div className="bg-surface-card rounded-lg border border-gray-700/50 p-4">
      <div className="flex items-center justify-between mb-2">
        <span className="text-xs text-gray-400 uppercase tracking-wider">VPIN</span>
        <Badge
          variant={status === 'safe' ? 'success' : status === 'caution' ? 'warning' : 'danger'}
          size="sm"
        >
          {status.toUpperCase()}
        </Badge>
      </div>
      <div className={clsx(
        'text-2xl font-bold',
        status === 'safe' ? 'text-profit' : status === 'caution' ? 'text-warning' : 'text-loss'
      )}>
        {formatPercentRaw(vpin * 100, 1)}
      </div>
      <div className="mt-2 h-1.5 bg-gray-700 rounded-full overflow-hidden">
        <div
          className={clsx(
            'h-full rounded-full',
            status === 'safe' ? 'bg-profit' : status === 'caution' ? 'bg-warning' : 'bg-loss'
          )}
          style={{ width: `${Math.min(ratio * 100, 100)}%` }}
        />
      </div>
      <p className="text-xs text-gray-500 mt-1">Limit: {formatPercentRaw(limit * 100, 0)}</p>
    </div>
  );
}

interface ConfirmationCardProps {
  ticks: number;
  required: number;
}

function ConfirmationCard({ ticks, required }: ConfirmationCardProps) {
  const ready = ticks >= required;

  return (
    <div className="bg-surface-card rounded-lg border border-gray-700/50 p-4">
      <div className="flex items-center justify-between mb-2">
        <span className="text-xs text-gray-400 uppercase tracking-wider">Confirmations</span>
        <Zap className={clsx('w-4 h-4', ready ? 'text-profit' : 'text-gray-500')} />
      </div>
      <div className={clsx(
        'text-2xl font-bold',
        ready ? 'text-profit' : 'text-gray-400'
      )}>
        {ticks}/{required}
      </div>
      <div className="flex gap-1 mt-2">
        {Array.from({ length: required }).map((_, i) => (
          <div
            key={i}
            className={clsx(
              'flex-1 h-2 rounded-full',
              i < ticks ? 'bg-profit' : 'bg-gray-700'
            )}
          />
        ))}
      </div>
      <p className="text-xs text-gray-500 mt-1">
        {ready ? 'Ready for entry' : 'Waiting...'}
      </p>
    </div>
  );
}

interface VolumeChartProps {
  buyVolume: number;
  sellVolume: number;
}

function VolumeChart({ buyVolume, sellVolume }: VolumeChartProps) {
  const data = [
    { name: 'Buy', value: buyVolume, fill: '#10b981' },
    { name: 'Sell', value: sellVolume, fill: '#ef4444' },
  ];

  return (
    <ResponsiveContainer width="100%" height="100%">
      <BarChart data={data} layout="vertical">
        <XAxis type="number" hide />
        <YAxis
          type="category"
          dataKey="name"
          width={50}
          tick={{ fill: '#9ca3af', fontSize: 12 }}
          axisLine={false}
          tickLine={false}
        />
        <Tooltip
          content={({ active, payload }) => {
            if (active && payload && payload.length) {
              const d = payload[0].payload;
              return (
                <div className="bg-surface-card border border-gray-700 rounded-lg px-3 py-2 shadow-lg">
                  <p className="text-sm font-medium" style={{ color: d.fill }}>{d.name}</p>
                  <p className="text-sm text-gray-100">{formatCompact(d.value)} USDT</p>
                </div>
              );
            }
            return null;
          }}
        />
        <Bar dataKey="value" radius={[0, 4, 4, 0]}>
          {data.map((entry, index) => (
            <Cell key={`cell-${index}`} fill={entry.fill} />
          ))}
        </Bar>
      </BarChart>
    </ResponsiveContainer>
  );
}

interface DepthChartProps {
  bidDepth: number;
  askDepth: number;
  imbalance: number;
}

function DepthChart({ bidDepth, askDepth, imbalance }: DepthChartProps) {
  const data = [
    { name: 'Bid', value: bidDepth, fill: '#10b981' },
    { name: 'Ask', value: askDepth, fill: '#ef4444' },
  ];

  return (
    <div className="h-full flex flex-col">
      <div className="flex-1">
        <ResponsiveContainer width="100%" height="100%">
          <BarChart data={data}>
            <XAxis
              dataKey="name"
              tick={{ fill: '#9ca3af', fontSize: 12 }}
              axisLine={false}
              tickLine={false}
            />
            <YAxis hide />
            <Tooltip
              content={({ active, payload }) => {
                if (active && payload && payload.length) {
                  const d = payload[0].payload;
                  return (
                    <div className="bg-surface-card border border-gray-700 rounded-lg px-3 py-2 shadow-lg">
                      <p className="text-sm font-medium" style={{ color: d.fill }}>{d.name} Depth</p>
                      <p className="text-sm text-gray-100">{formatCompact(d.value)} USDT</p>
                    </div>
                  );
                }
                return null;
              }}
            />
            <ReferenceLine y={15000} stroke="#6b7280" strokeDasharray="3 3" />
            <Bar dataKey="value" radius={[4, 4, 0, 0]}>
              {data.map((entry, index) => (
                <Cell key={`cell-${index}`} fill={entry.fill} />
              ))}
            </Bar>
          </BarChart>
        </ResponsiveContainer>
      </div>
      <div className="text-center text-xs text-gray-500 mt-2">
        Imbalance: <span className={imbalance > 0 ? 'text-profit' : 'text-loss'}>
          {formatPercentRaw(imbalance * 100, 2)}
        </span>
      </div>
    </div>
  );
}

interface AbsorptionSignalProps {
  label: string;
  active: boolean;
  _description: string;
}

function AbsorptionSignal({ label, active, _description }: AbsorptionSignalProps) {
  return (
    <div className={clsx(
      'rounded-lg p-3 text-center border',
      active
        ? 'bg-profit/10 border-profit/30'
        : 'bg-gray-800/50 border-gray-700/50'
    )}>
      <div className={clsx(
        'text-sm font-medium',
        active ? 'text-profit' : 'text-gray-500'
      )}>
        {label}
      </div>
      <div className={clsx(
        'text-xs mt-1',
        active ? 'text-profit/70' : 'text-gray-600'
      )}>
        {active ? 'Active' : 'Inactive'}
      </div>
    </div>
  );
}

interface QualityGateProps {
  name: string;
  current: number;
  limit: number;
  unit: string;
  inverse?: boolean;
}

function QualityGate({ name, current, limit, unit, inverse = false }: QualityGateProps) {
  const pass = inverse ? current <= limit : current >= limit;
  const percent = inverse
    ? Math.min((current / limit) * 100, 100)
    : Math.min((current / limit) * 100, 100);

  return (
    <div className="flex items-center gap-3">
      <div className={clsx(
        'w-2 h-2 rounded-full',
        pass ? 'bg-profit' : 'bg-loss'
      )} />
      <div className="flex-1">
        <div className="flex items-center justify-between text-sm">
          <span className="text-gray-400">{name}</span>
          <span className={pass ? 'text-profit' : 'text-loss'}>
            {unit === 'USDT' ? formatCompact(current) : current.toFixed(4)} {unit}
          </span>
        </div>
        <div className="mt-1 h-1 bg-gray-700 rounded-full overflow-hidden">
          <div
            className={clsx('h-full rounded-full', pass ? 'bg-profit' : 'bg-loss')}
            style={{ width: `${percent}%` }}
          />
        </div>
      </div>
    </div>
  );
}
