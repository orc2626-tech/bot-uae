import { useAppState } from '../../hooks/useAppState';
import { Card } from '../common/Card';
import { Check, X, AlertTriangle } from 'lucide-react';
import clsx from 'clsx';
import { formatPercentRaw } from '../../utils/formatters';

interface SignalConditionsProps {
  symbol: string;
}

export function SignalConditions({ symbol }: SignalConditionsProps) {
  const { data } = useAppState();
  const market = data?.markets[symbol];
  const runtime = data?.runtime;

  if (!market) {
    return (
      <Card title="Entry Conditions">
        <div className="text-center text-gray-500 py-8">
          Select a symbol to view conditions
        </div>
      </Card>
    );
  }

  const conditions = [
    {
      name: 'Kill Switch',
      pass: !runtime?.kill_switch,
      value: runtime?.kill_switch ? 'ON' : 'OFF',
      required: 'OFF',
      category: 'safety',
    },
    {
      name: 'Not Paused',
      pass: !runtime?.paused,
      value: runtime?.paused ? 'PAUSED' : 'RUNNING',
      required: 'RUNNING',
      category: 'safety',
    },
    {
      name: 'Indicators Ready',
      pass: market.indicators_ready,
      value: market.indicators_ready ? 'YES' : 'NO',
      required: 'YES',
      category: 'warmup',
    },
    {
      name: '15m Trend OK',
      pass: market.trend_15m_ok,
      value: market.trend_15m_ok ? 'BULLISH' : 'BEARISH',
      required: 'BULLISH (Lane A)',
      category: 'trend',
    },
    {
      name: 'Price vs EMA',
      pass: market.dev_below_ema_pct > 0,
      value: `${market.dev_below_ema_pct >= 0 ? '-' : '+'}${formatPercentRaw(Math.abs(market.dev_below_ema_pct), 3)}`,
      required: 'Below EMA',
      category: 'trend',
    },
    {
      name: 'Deviation vs Threshold',
      pass: market.dev_below_ema_pct >= market.final_threshold_pct,
      value: formatPercentRaw(market.dev_below_ema_pct, 3),
      required: `>= ${formatPercentRaw(market.final_threshold_pct, 3)}`,
      category: 'entry',
    },
    {
      name: 'RSI',
      pass: market.rsi <= 65,
      value: market.rsi.toFixed(1),
      required: '<= 65',
      category: 'entry',
    },
    {
      name: 'Spread',
      pass: market.spread_pct <= 0.07,
      value: formatPercentRaw(market.spread_pct, 4),
      required: '<= 0.07%',
      category: 'quality',
    },
    {
      name: 'VPIN',
      pass: market.vpin <= market.vpin_limit,
      value: formatPercentRaw(market.vpin * 100, 1),
      required: `<= ${formatPercentRaw(market.vpin_limit * 100, 0)}`,
      category: 'flow',
    },
    {
      name: 'Bid Depth',
      pass: market.depth_bid_usdt >= 15000,
      value: `${(market.depth_bid_usdt / 1000).toFixed(1)}K`,
      required: '>= 15K USDT',
      category: 'quality',
    },
    {
      name: 'Confirmation Ticks',
      pass: market.confirm_buy_ticks >= 2,
      value: `${market.confirm_buy_ticks}/2`,
      required: '>= 2',
      category: 'entry',
    },
  ];

  const categories = [
    { key: 'safety', label: 'Safety Gates' },
    { key: 'warmup', label: 'Warmup' },
    { key: 'trend', label: 'Trend Filters' },
    { key: 'entry', label: 'Entry Conditions' },
    { key: 'quality', label: 'Quality Gates' },
    { key: 'flow', label: 'Order Flow' },
  ];

  const passCount = conditions.filter(c => c.pass).length;
  const allPass = passCount === conditions.length;

  return (
    <Card
      title="Entry Conditions"
      subtitle={`${passCount}/${conditions.length} passing`}
      action={
        <div className={clsx(
          'px-2 py-1 rounded text-xs font-medium',
          allPass ? 'bg-profit/20 text-profit' : 'bg-gray-700 text-gray-400'
        )}>
          {allPass ? 'READY' : 'BLOCKED'}
        </div>
      }
    >
      <div className="space-y-4">
        {market.primary_blocker && market.primary_blocker !== 'PASS' && (
          <div className="bg-loss/10 border border-loss/30 rounded-lg p-3">
            <div className="flex items-center gap-2 text-loss">
              <AlertTriangle className="w-4 h-4" />
              <span className="text-sm font-medium">Primary Blocker</span>
            </div>
            <p className="mt-1 text-sm text-gray-300">{market.primary_blocker}</p>
          </div>
        )}

        {categories.map(({ key, label }) => {
          const categoryConditions = conditions.filter(c => c.category === key);
          if (categoryConditions.length === 0) return null;

          return (
            <div key={key}>
              <h4 className="text-xs font-medium text-gray-500 uppercase tracking-wider mb-2">
                {label}
              </h4>
              <div className="space-y-1">
                {categoryConditions.map((condition) => (
                  <ConditionRow key={condition.name} condition={condition} />
                ))}
              </div>
            </div>
          );
        })}
      </div>
    </Card>
  );
}

interface ConditionRowProps {
  condition: {
    name: string;
    pass: boolean;
    value: string;
    required: string;
  };
}

function ConditionRow({ condition }: ConditionRowProps) {
  return (
    <div className={clsx(
      'flex items-center justify-between p-2 rounded-lg',
      condition.pass ? 'bg-profit/5' : 'bg-loss/5'
    )}>
      <div className="flex items-center gap-2">
        {condition.pass ? (
          <Check className="w-4 h-4 text-profit" />
        ) : (
          <X className="w-4 h-4 text-loss" />
        )}
        <span className="text-sm text-gray-300">{condition.name}</span>
      </div>
      <div className="text-right">
        <span className={clsx(
          'text-sm font-medium',
          condition.pass ? 'text-profit' : 'text-loss'
        )}>
          {condition.value}
        </span>
        <span className="text-xs text-gray-500 ml-2">({condition.required})</span>
      </div>
    </div>
  );
}
