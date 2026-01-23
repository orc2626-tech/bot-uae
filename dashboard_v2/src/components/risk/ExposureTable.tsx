import { useAppState } from '../../hooks/useAppState';
import { Card } from '../common/Card';
import { Badge } from '../common/Badge';
import { formatUSD, formatQuantity } from '../../utils/formatters';
import { Wallet, Bot, User } from 'lucide-react';
import clsx from 'clsx';

export function ExposureTable() {
  const { data } = useAppState();
  const positions = data?.positions ?? [];
  const manualHoldings = data?.manual_holdings ?? [];
  const exposure = data?.exposure_summary;
  const markets = data?.markets ?? {};

  const totalExposure = positions.reduce((sum, pos) => {
    const market = markets[pos.symbol];
    const price = market?.last_price ?? pos.entry_price;
    return sum + (pos.qty * price);
  }, 0) + manualHoldings.reduce((sum, h) => sum + h.value_usdt, 0);

  return (
    <Card
      title="Exposure Breakdown"
      subtitle={`Total: ${formatUSD(totalExposure)}`}
      action={
        <div className="flex items-center gap-2">
          <span className="text-xs text-gray-400">
            {exposure?.exposures ?? 0}/{exposure?.max_open_positions ?? 1}
          </span>
          <div className="w-16 h-2 bg-gray-700 rounded-full overflow-hidden">
            <div
              className={clsx(
                'h-full rounded-full',
                (exposure?.exposures ?? 0) >= (exposure?.max_open_positions ?? 1)
                  ? 'bg-loss'
                  : 'bg-profit'
              )}
              style={{
                width: `${Math.min(((exposure?.exposures ?? 0) / (exposure?.max_open_positions ?? 1)) * 100, 100)}%`
              }}
            />
          </div>
        </div>
      }
    >
      <div className="space-y-4">
        {positions.length > 0 && (
          <div>
            <div className="flex items-center gap-2 mb-2">
              <Bot className="w-4 h-4 text-primary-400" />
              <span className="text-xs font-medium text-gray-400 uppercase tracking-wider">
                Bot Positions ({positions.length})
              </span>
            </div>
            <div className="space-y-2">
              {positions.map((pos) => {
                const market = markets[pos.symbol];
                const currentPrice = market?.last_price ?? pos.entry_price;
                const value = pos.qty * currentPrice;
                const pnl = pos.qty * (currentPrice - pos.entry_price);
                const pnlPercent = ((currentPrice - pos.entry_price) / pos.entry_price) * 100;

                return (
                  <div
                    key={pos.list_client_order_id || pos.symbol}
                    className="flex items-center justify-between p-3 bg-gray-800/50 rounded-lg"
                  >
                    <div className="flex items-center gap-3">
                      <div>
                        <div className="flex items-center gap-2">
                          <span className="font-medium text-gray-100">{pos.symbol}</span>
                          {pos.adopted && (
                            <Badge variant="warning" size="sm">Adopted</Badge>
                          )}
                        </div>
                        <span className="text-xs text-gray-500">
                          {formatQuantity(pos.qty, pos.symbol)} units
                        </span>
                      </div>
                    </div>
                    <div className="text-right">
                      <div className="font-medium text-gray-100">{formatUSD(value)}</div>
                      <div className={clsx(
                        'text-xs',
                        pnl >= 0 ? 'text-profit' : 'text-loss'
                      )}>
                        {pnl >= 0 ? '+' : ''}{formatUSD(pnl)} ({pnlPercent >= 0 ? '+' : ''}{pnlPercent.toFixed(2)}%)
                      </div>
                    </div>
                  </div>
                );
              })}
            </div>
          </div>
        )}

        {manualHoldings.length > 0 && (
          <div>
            <div className="flex items-center gap-2 mb-2">
              <User className="w-4 h-4 text-warning" />
              <span className="text-xs font-medium text-gray-400 uppercase tracking-wider">
                Manual Holdings ({manualHoldings.length})
              </span>
            </div>
            <div className="space-y-2">
              {manualHoldings.map((holding) => (
                <div
                  key={holding.symbol}
                  className="flex items-center justify-between p-3 bg-gray-800/50 rounded-lg"
                >
                  <div>
                    <span className="font-medium text-gray-100">{holding.symbol}</span>
                    <span className="text-xs text-gray-500 ml-2">
                      {formatQuantity(holding.qty, holding.symbol)} {holding.asset}
                    </span>
                  </div>
                  <div className="font-medium text-gray-100">
                    {formatUSD(holding.value_usdt)}
                  </div>
                </div>
              ))}
            </div>
          </div>
        )}

        {positions.length === 0 && manualHoldings.length === 0 && (
          <div className="flex flex-col items-center justify-center py-8 text-gray-500">
            <Wallet className="w-8 h-8 mb-2 opacity-50" />
            <p className="text-sm">No active exposure</p>
          </div>
        )}

        <div className="border-t border-gray-700/50 pt-3">
          <div className="grid grid-cols-3 gap-3 text-center">
            <div>
              <div className="text-xs text-gray-500">Bot</div>
              <div className="text-sm font-medium text-primary-400">
                {exposure?.bot_positions ?? 0}
              </div>
            </div>
            <div>
              <div className="text-xs text-gray-500">Manual</div>
              <div className="text-sm font-medium text-warning">
                {exposure?.manual_holdings ?? 0}
              </div>
            </div>
            <div>
              <div className="text-xs text-gray-500">Total</div>
              <div className="text-sm font-medium text-gray-100">
                {exposure?.exposures ?? 0}
              </div>
            </div>
          </div>
        </div>
      </div>
    </Card>
  );
}
