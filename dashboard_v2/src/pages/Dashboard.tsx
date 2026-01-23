import { useAppState } from '../hooks/useAppState';
import { StatCard } from '../components/common/Card';
import { LoadingPage } from '../components/common/Loading';
import { SessionIndicator, RiskMeter, OpenPositionsTable, RecentSignals, BlockerStats } from '../components/dashboard';
import { Activity, TrendingUp, Zap, DollarSign } from 'lucide-react';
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
          subtitle={`${runtime.signals_today} signals`}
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
    </div>
  );
}
