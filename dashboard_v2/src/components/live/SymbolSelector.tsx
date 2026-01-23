import { useAppState } from '../../hooks/useAppState';
import { TrendingUp, TrendingDown, Activity } from 'lucide-react';
import clsx from 'clsx';
import { formatPrice, formatPercentRaw } from '../../utils/formatters';

interface SymbolSelectorProps {
  selectedSymbol: string;
  onSelectSymbol: (symbol: string) => void;
}

export function SymbolSelector({ selectedSymbol, onSelectSymbol }: SymbolSelectorProps) {
  const { data } = useAppState();
  const markets = data?.markets ?? {};
  const positions = data?.positions ?? [];

  const symbols = Object.keys(markets);

  if (symbols.length === 0) {
    return (
      <div className="flex gap-2 p-2 bg-surface-card rounded-lg border border-gray-700/50">
        <div className="px-4 py-2 text-gray-500 text-sm">No symbols available</div>
      </div>
    );
  }

  return (
    <div className="flex gap-2 p-2 bg-surface-card rounded-lg border border-gray-700/50 overflow-x-auto">
      {symbols.map((symbol) => {
        const market = markets[symbol];
        const hasPosition = positions.some(p => p.symbol === symbol);
        const priceChange = market.ema > 0
          ? ((market.last_price - market.ema) / market.ema) * 100
          : 0;
        const isUp = priceChange >= 0;

        return (
          <button
            key={symbol}
            onClick={() => onSelectSymbol(symbol)}
            className={clsx(
              'flex items-center gap-3 px-4 py-2 rounded-lg transition-all min-w-fit',
              selectedSymbol === symbol
                ? 'bg-primary-500/20 border border-primary-500/50'
                : 'hover:bg-surface-hover border border-transparent'
            )}
          >
            <div className="flex flex-col items-start">
              <div className="flex items-center gap-2">
                <span className={clsx(
                  'font-semibold',
                  selectedSymbol === symbol ? 'text-primary-400' : 'text-gray-200'
                )}>
                  {symbol.replace('USDT', '')}
                </span>
                {hasPosition && (
                  <Activity className="w-3 h-3 text-profit animate-pulse" />
                )}
              </div>
              <span className="text-xs text-gray-500">
                {formatPrice(market.last_price || market.bid, symbol.includes('BTC') ? 2 : 2)}
              </span>
            </div>
            <div className={clsx(
              'flex items-center gap-1 text-xs font-medium',
              isUp ? 'text-profit' : 'text-loss'
            )}>
              {isUp ? (
                <TrendingUp className="w-3 h-3" />
              ) : (
                <TrendingDown className="w-3 h-3" />
              )}
              {isUp ? '+' : ''}{formatPercentRaw(priceChange, 2)}
            </div>
          </button>
        );
      })}
    </div>
  );
}
