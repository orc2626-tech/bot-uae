import { useAppState } from '../../hooks/useAppState';
import { Card } from '../common/Card';
import { StatusBadge } from '../common/Badge';
import { formatPrice, formatQuantity, formatTimeAgo, formatUSD } from '../../utils/formatters';
import { TrendingUp, TrendingDown, Clock, AlertCircle } from 'lucide-react';
import clsx from 'clsx';

export function OpenPositionsTable() {
  const { data } = useAppState();
  const positions = data?.positions ?? [];
  const markets = data?.markets ?? {};

  if (positions.length === 0) {
    return (
      <Card title="Open Positions" subtitle="Currently active trades">
        <div className="flex flex-col items-center justify-center py-8 text-gray-500">
          <AlertCircle className="w-8 h-8 mb-2 opacity-50" />
          <p className="text-sm">No open positions</p>
        </div>
      </Card>
    );
  }

  return (
    <Card title="Open Positions" subtitle={`${positions.length} active`}>
      <div className="overflow-x-auto">
        <table className="w-full text-sm">
          <thead>
            <tr className="text-xs text-gray-500 uppercase tracking-wider border-b border-gray-700/50">
              <th className="text-left py-2 px-2">Symbol</th>
              <th className="text-right py-2 px-2">Entry</th>
              <th className="text-right py-2 px-2">Current</th>
              <th className="text-right py-2 px-2">P&L</th>
              <th className="text-right py-2 px-2">TP/SL</th>
              <th className="text-center py-2 px-2">Status</th>
              <th className="text-right py-2 px-2">Age</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-gray-700/30">
            {positions.map((pos) => {
              const market = markets[pos.symbol];
              const currentPrice = market?.last_price ?? market?.bid ?? 0;
              const pnlPercent = pos.entry_price > 0
                ? ((currentPrice - pos.entry_price) / pos.entry_price) * 100
                : 0;
              const pnlUsdt = pos.qty * (currentPrice - pos.entry_price);
              const isProfit = pnlPercent >= 0;

              return (
                <tr key={pos.list_client_order_id || pos.symbol} className="hover:bg-surface-hover/50">
                  <td className="py-3 px-2">
                    <div className="flex items-center gap-2">
                      <span className="font-medium text-gray-100">{pos.symbol}</span>
                      {pos.adopted && (
                        <span className="text-xs text-warning">(adopted)</span>
                      )}
                    </div>
                    <div className="text-xs text-gray-500">
                      {formatQuantity(pos.qty, pos.symbol)} @ {formatPrice(pos.entry_price)}
                    </div>
                  </td>
                  <td className="py-3 px-2 text-right">
                    <span className="text-gray-300">{formatUSD(pos.entry_price)}</span>
                  </td>
                  <td className="py-3 px-2 text-right">
                    <span className={clsx(
                      'font-medium',
                      isProfit ? 'text-profit' : 'text-loss'
                    )}>
                      {formatUSD(currentPrice)}
                    </span>
                  </td>
                  <td className="py-3 px-2 text-right">
                    <div className="flex items-center justify-end gap-1">
                      {isProfit ? (
                        <TrendingUp className="w-3 h-3 text-profit" />
                      ) : (
                        <TrendingDown className="w-3 h-3 text-loss" />
                      )}
                      <span className={clsx(
                        'font-medium',
                        isProfit ? 'text-profit' : 'text-loss'
                      )}>
                        {isProfit ? '+' : ''}{pnlPercent.toFixed(2)}%
                      </span>
                    </div>
                    <div className={clsx(
                      'text-xs',
                      isProfit ? 'text-profit/70' : 'text-loss/70'
                    )}>
                      {isProfit ? '+' : ''}{formatUSD(pnlUsdt)}
                    </div>
                  </td>
                  <td className="py-3 px-2 text-right">
                    <div className="text-xs">
                      <span className="text-profit">{formatUSD(pos.tp_price)}</span>
                      <span className="text-gray-600 mx-1">/</span>
                      <span className="text-loss">{formatUSD(pos.sl_stop)}</span>
                    </div>
                    {pos.oco_active && (
                      <span className="text-xs text-gray-500">OCO Active</span>
                    )}
                  </td>
                  <td className="py-3 px-2 text-center">
                    <StatusBadge status={pos.stage} />
                  </td>
                  <td className="py-3 px-2 text-right">
                    <div className="flex items-center justify-end gap-1 text-gray-400">
                      <Clock className="w-3 h-3" />
                      <span className="text-xs">{formatTimeAgo(pos.opened_at_ms)}</span>
                    </div>
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
    </Card>
  );
}
