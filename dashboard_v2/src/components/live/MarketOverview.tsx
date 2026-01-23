import { useAppState } from '../../hooks/useAppState';
import { Card } from '../common/Card';
import { Badge } from '../common/Badge';
import { TrendingUp, TrendingDown } from 'lucide-react';
import clsx from 'clsx';
import { formatPrice, formatPercentRaw, formatCompact } from '../../utils/formatters';

interface MarketOverviewProps {
  symbol: string;
}

export function MarketOverview({ symbol }: MarketOverviewProps) {
  const { data } = useAppState();
  const market = data?.markets[symbol];

  if (!market) {
    return (
      <Card title="Market Overview">
        <div className="text-center text-gray-500 py-8">
          Select a symbol to view market data
        </div>
      </Card>
    );
  }

  const spread = market.ask - market.bid;

  return (
    <Card title="Market Overview" subtitle={symbol}>
      <div className="space-y-4">
        <div className="grid grid-cols-3 gap-3">
          <PriceBox
            label="Bid"
            price={market.bid}
            qty={market.bid_qty}
            color="text-profit"
            symbol={symbol}
          />
          <div className="flex flex-col items-center justify-center bg-gray-800/50 rounded-lg p-3">
            <span className="text-xs text-gray-400">Spread</span>
            <span className="text-lg font-semibold text-gray-200">
              {formatPercentRaw(market.spread_pct, 4)}
            </span>
            <span className="text-xs text-gray-500">{formatPrice(spread, 4)}</span>
          </div>
          <PriceBox
            label="Ask"
            price={market.ask}
            qty={market.ask_qty}
            color="text-loss"
            symbol={symbol}
          />
        </div>

        <div className="grid grid-cols-2 gap-3">
          <IndicatorBox
            label="EMA (1m)"
            value={formatPrice(market.ema, symbol.includes('BTC') ? 2 : 2)}
            status={market.last_price > market.ema ? 'above' : 'below'}
          />
          <IndicatorBox
            label="EMA (15m)"
            value={formatPrice(market.ema_15m, symbol.includes('BTC') ? 2 : 2)}
            status={market.last_15m_close > market.ema_15m ? 'above' : 'below'}
          />
        </div>

        <div className="grid grid-cols-3 gap-3">
          <MetricBox
            label="RSI"
            value={market.rsi.toFixed(1)}
            status={market.rsi <= 30 ? 'oversold' : market.rsi >= 70 ? 'overbought' : 'neutral'}
          />
          <MetricBox
            label="ATR %"
            value={formatPercentRaw(market.atr_pct, 2)}
            status="neutral"
          />
          <MetricBox
            label="Dev %"
            value={formatPercentRaw(market.dev_below_ema_pct, 3)}
            status={market.dev_below_ema_pct > 0 ? 'below' : 'above'}
          />
        </div>

        <div className="border-t border-gray-700/50 pt-3">
          <div className="flex items-center justify-between">
            <span className="text-xs text-gray-400">15m Trend</span>
            <div className="flex items-center gap-2">
              <Badge
                variant={market.trend_15m_ok ? 'success' : 'danger'}
                dot
              >
                {market.trend_15m_ok ? 'BULLISH' : 'BEARISH'}
              </Badge>
              <span className="text-xs text-gray-500">
                Slope: {formatPercentRaw(market.ema_15m_slope_pct, 3)}
              </span>
            </div>
          </div>
        </div>

        <div className="border-t border-gray-700/50 pt-3">
          <div className="flex items-center justify-between">
            <span className="text-xs text-gray-400">Dynamic Threshold</span>
            <span className="text-sm font-medium text-gray-200">
              {formatPercentRaw(market.final_threshold_pct, 3)}
            </span>
          </div>
          <div className="mt-2 h-2 bg-gray-700 rounded-full overflow-hidden relative">
            <div
              className={clsx(
                'h-full rounded-full transition-all',
                market.dev_below_ema_pct >= market.final_threshold_pct ? 'bg-profit' : 'bg-warning'
              )}
              style={{
                width: `${Math.min((market.dev_below_ema_pct / market.final_threshold_pct) * 100, 100)}%`
              }}
            />
          </div>
          <div className="flex justify-between mt-1 text-xs text-gray-500">
            <span>Current: {formatPercentRaw(market.dev_below_ema_pct, 3)}</span>
            <span>Required: {formatPercentRaw(market.final_threshold_pct, 3)}</span>
          </div>
        </div>
      </div>
    </Card>
  );
}

interface PriceBoxProps {
  label: string;
  price: number;
  qty: number;
  color: string;
  symbol: string;
}

function PriceBox({ label, price, qty, color, symbol }: PriceBoxProps) {
  return (
    <div className="bg-gray-800/50 rounded-lg p-3">
      <span className="text-xs text-gray-400">{label}</span>
      <div className={clsx('text-lg font-semibold', color)}>
        {formatPrice(price, symbol.includes('BTC') ? 2 : 2)}
      </div>
      <span className="text-xs text-gray-500">Qty: {formatCompact(qty)}</span>
    </div>
  );
}

interface IndicatorBoxProps {
  label: string;
  value: string;
  status: 'above' | 'below';
}

function IndicatorBox({ label, value, status }: IndicatorBoxProps) {
  return (
    <div className="bg-gray-800/50 rounded-lg p-3">
      <div className="flex items-center justify-between mb-1">
        <span className="text-xs text-gray-400">{label}</span>
        {status === 'above' ? (
          <TrendingUp className="w-3 h-3 text-profit" />
        ) : (
          <TrendingDown className="w-3 h-3 text-loss" />
        )}
      </div>
      <div className="text-lg font-semibold text-gray-200">{value}</div>
      <span className={clsx(
        'text-xs',
        status === 'above' ? 'text-profit' : 'text-loss'
      )}>
        Price {status}
      </span>
    </div>
  );
}

interface MetricBoxProps {
  label: string;
  value: string;
  status: 'oversold' | 'overbought' | 'neutral' | 'above' | 'below';
}

function MetricBox({ label, value, status }: MetricBoxProps) {
  const getColor = () => {
    switch (status) {
      case 'oversold':
      case 'below':
        return 'text-profit';
      case 'overbought':
      case 'above':
        return 'text-loss';
      default:
        return 'text-gray-200';
    }
  };

  return (
    <div className="bg-gray-800/50 rounded-lg p-3 text-center">
      <span className="text-xs text-gray-400">{label}</span>
      <div className={clsx('text-lg font-semibold', getColor())}>{value}</div>
    </div>
  );
}
