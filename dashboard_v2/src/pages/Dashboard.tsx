import { useAppState } from '../hooks/useAppState';
import { StatCard, Card } from '../components/common/Card';
import { LoadingPage } from '../components/common/Loading';
import { SessionIndicator, RiskMeter, OpenPositionsTable, RecentSignals, BlockerStats } from '../components/dashboard';
import { Activity, TrendingUp, Zap, DollarSign, AlertTriangle, Clock, Target } from 'lucide-react';
import { formatUSD } from '../utils/formatters';

export function Dashboard() {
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

  const { runtime, account, positions, exposure_summary } = data;

  const totalPositionValue = positions.reduce((sum, pos) => {
    const market = data.markets[pos.symbol];
    const price = market?.last_price ?? pos.entry_price;
    return sum + (pos.qty * price);
  }, 0);

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-bold text-gray-100">Dashboard</h1>
        <p className="text-gray-400 text-sm mt-1">
          Real-time overview of AURORA Spot Nexus
        </p>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
        <StatCard
          title="USDT Balance"
          value={formatUSD(account.usdt_free)}
          subtitle="Available"
          icon={<DollarSign className="w-5 h-5" />}
        />
        <StatCard
          title="Open Positions"
          value={`${exposure_summary.exposures}/${exposure_summary.max_open_positions}`}
          subtitle={totalPositionValue > 0 ? formatUSD(totalPositionValue) : 'No exposure'}
          trend={exposure_summary.exposures > 0 ? 'up' : 'neutral'}
          icon={<Activity className="w-5 h-5" />}
        />
        <StatCard
          title="Trades Today"
          value={`${runtime.trades_today}/${runtime.max_trades_per_day}`}
          subtitle={`${runtime.trades_remaining ?? (runtime.max_trades_per_day - runtime.trades_today)} remaining`}
          icon={<Zap className="w-5 h-5" />}
        />
        <StatCard
          title="Entry Fills"
          value={runtime.entry_fills_today}
          subtitle={`${runtime.exit_fills_today} exits`}
          icon={<TrendingUp className="w-5 h-5" />}
        />
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
        <div className="lg:col-span-2">
          <OpenPositionsTable />
        </div>
        <div>
          <SessionIndicator />
        </div>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
        <div>
          <RiskMeter />
        </div>
        <div>
          <RecentSignals />
        </div>
        <div>
          <BlockerStats />
        </div>
      </div>

      {/* Trade Activity & Symbols Section */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        {/* Configured Symbols */}
        <Card title="Configured Symbols" icon={<Target className="w-5 h-5" />}>
          <div className="space-y-3">
            <div className="flex flex-wrap gap-2">
              {(runtime.configured_symbols ?? []).map((symbol) => (
                <span
                  key={symbol}
                  className="px-3 py-1 bg-primary/20 text-primary rounded-full text-sm font-medium"
                >
                  {symbol}
                </span>
              ))}
              {(!runtime.configured_symbols || runtime.configured_symbols.length === 0) && (
                <span className="text-gray-500 text-sm">No symbols configured</span>
              )}
            </div>
            <div className="text-xs text-gray-500">
              Max {runtime.max_trades_per_symbol ?? 4} trades per symbol per day
            </div>
          </div>
        </Card>

        {/* Trades by Symbol */}
        <Card title="Trades by Symbol" icon={<Activity className="w-5 h-5" />}>
          <div className="space-y-2">
            {Object.entries(runtime.trades_today_by_symbol ?? {}).length > 0 ? (
              Object.entries(runtime.trades_today_by_symbol).map(([symbol, count]) => (
                <div key={symbol} className="flex justify-between items-center">
                  <span className="text-gray-300">{symbol}</span>
                  <span className={`font-mono ${count >= (runtime.max_trades_per_symbol ?? 4) ? 'text-loss' : 'text-gray-400'}`}>
                    {count}/{runtime.max_trades_per_symbol ?? 4}
                  </span>
                </div>
              ))
            ) : (
              <div className="text-gray-500 text-sm">No trades recorded today</div>
            )}
          </div>
        </Card>
      </div>

      {/* Blocked Reason & Cooldown */}
      {(runtime.blocked_reason || runtime.cooldown_active) && (
        <Card title="Current Status" icon={<AlertTriangle className="w-5 h-5 text-warning" />}>
          <div className="space-y-3">
            {runtime.blocked_reason && (
              <div className="flex items-center gap-3">
                <span className="text-gray-400">Blocked:</span>
                <span className="px-2 py-1 bg-loss/20 text-loss rounded text-sm font-mono">
                  {runtime.blocked_reason}
                </span>
              </div>
            )}
            {runtime.cooldown_active && (
              <div className="flex items-center gap-3">
                <Clock className="w-4 h-4 text-warning" />
                <span className="text-warning">
                  Cooldown active until {new Date(runtime.cooldown_until_ms).toLocaleTimeString()}
                </span>
              </div>
            )}
          </div>
        </Card>
      )}
    </div>
  );
}
