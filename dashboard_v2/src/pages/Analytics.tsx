import { useAppState } from '../hooks/useAppState';
import { LoadingPage } from '../components/common/Loading';
import { Card } from '../components/common/Card';
import { Badge } from '../components/common/Badge';
import { BarChart, Bar, XAxis, YAxis, Tooltip, ResponsiveContainer, Cell, PieChart, Pie } from 'recharts';
import { TrendingUp, BarChart3, Calendar } from 'lucide-react';
import { formatPercentRaw } from '../utils/formatters';

export function Analytics() {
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

  const blockerCounts = data.diagnostics?.blocker_counts_60m ?? {};
  const blockerBySymbol = data.diagnostics?.blocker_counts_60m_by_symbol ?? {};

  const blockerData = Object.entries(blockerCounts)
    .map(([name, count]) => ({ name, count }))
    .sort((a, b) => b.count - a.count)
    .slice(0, 10);

  const symbolData = Object.entries(blockerBySymbol).map(([symbol, blockers]) => {
    const total = Object.values(blockers).reduce((sum, count) => sum + count, 0);
    return { symbol, total, blockers };
  });

  const runtime = data.runtime;

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-bold text-gray-100">Analytics</h1>
        <p className="text-gray-400 text-sm mt-1">
          Performance metrics and trading statistics
        </p>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
        <StatBox
          title="Trades Today"
          value={runtime.trades_today}
          subtitle={`of ${runtime.max_trades_per_day} max`}
          icon={TrendingUp}
        />
        <StatBox
          title="Signals Today"
          value={runtime.signals_today}
          subtitle="entry signals generated"
          icon={BarChart3}
        />
        <StatBox
          title="Entry Fills"
          value={runtime.entry_fills_today}
          subtitle="successful entries"
          icon={TrendingUp}
        />
        <StatBox
          title="Exit Fills"
          value={runtime.exit_fills_today}
          subtitle="positions closed"
          icon={TrendingUp}
        />
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        <Card title="Blocker Distribution" subtitle="Last 60 minutes">
          {blockerData.length === 0 ? (
            <div className="flex items-center justify-center h-64 text-gray-500">
              No blocker data available
            </div>
          ) : (
            <div className="h-64">
              <ResponsiveContainer width="100%" height="100%">
                <BarChart data={blockerData} layout="vertical" margin={{ left: 10, right: 10 }}>
                  <XAxis type="number" hide />
                  <YAxis
                    type="category"
                    dataKey="name"
                    width={100}
                    tick={{ fill: '#9ca3af', fontSize: 11 }}
                    axisLine={false}
                    tickLine={false}
                  />
                  <Tooltip
                    content={({ active, payload }) => {
                      if (active && payload && payload.length) {
                        const d = payload[0].payload;
                        return (
                          <div className="bg-surface-card border border-gray-700 rounded-lg px-3 py-2 shadow-lg">
                            <p className="text-sm font-medium text-gray-100">{d.name}</p>
                            <p className="text-sm text-gray-400">{d.count} blocks</p>
                          </div>
                        );
                      }
                      return null;
                    }}
                  />
                  <Bar dataKey="count" radius={[0, 4, 4, 0]}>
                    {blockerData.map((entry, index) => (
                      <Cell
                        key={`cell-${index}`}
                        fill={getBlockerColor(entry.name)}
                      />
                    ))}
                  </Bar>
                </BarChart>
              </ResponsiveContainer>
            </div>
          )}
        </Card>

        <Card title="Blocks by Symbol" subtitle="Distribution per symbol">
          {symbolData.length === 0 ? (
            <div className="flex items-center justify-center h-64 text-gray-500">
              No symbol data available
            </div>
          ) : (
            <div className="h-64">
              <ResponsiveContainer width="100%" height="100%">
                <PieChart>
                  <Pie
                    data={symbolData}
                    dataKey="total"
                    nameKey="symbol"
                    cx="50%"
                    cy="50%"
                    outerRadius={80}
                    label={({ symbol, percent }) => `${symbol} ${(percent * 100).toFixed(0)}%`}
                  >
                    {symbolData.map((entry, index) => (
                      <Cell
                        key={`cell-${index}`}
                        fill={index === 0 ? '#f59e0b' : '#3b82f6'}
                      />
                    ))}
                  </Pie>
                  <Tooltip
                    content={({ active, payload }) => {
                      if (active && payload && payload.length) {
                        const d = payload[0].payload;
                        return (
                          <div className="bg-surface-card border border-gray-700 rounded-lg px-3 py-2 shadow-lg">
                            <p className="text-sm font-medium text-gray-100">{d.symbol}</p>
                            <p className="text-sm text-gray-400">{d.total} total blocks</p>
                          </div>
                        );
                      }
                      return null;
                    }}
                  />
                </PieChart>
              </ResponsiveContainer>
            </div>
          )}
        </Card>
      </div>

      <Card title="Trading Activity Summary" subtitle="Current session metrics">
        <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
          <MetricCard
            label="Trade Rate"
            value={runtime.max_trades_per_day > 0
              ? formatPercentRaw((runtime.trades_today / runtime.max_trades_per_day) * 100, 0)
              : '0%'}
            description="of daily limit used"
          />
          <MetricCard
            label="Signal Conversion"
            value={runtime.signals_today > 0
              ? formatPercentRaw((runtime.entry_fills_today / runtime.signals_today) * 100, 0)
              : '0%'}
            description="signals to fills"
          />
          <MetricCard
            label="Entry Cooldown"
            value={`${runtime.min_seconds_between_entries}s`}
            description="between entries"
          />
          <MetricCard
            label="Max Positions"
            value={runtime.max_open_positions.toString()}
            description="concurrent limit"
          />
        </div>
      </Card>

      <div className="bg-surface-card rounded-lg border border-gray-700/50 p-6">
        <div className="flex items-start gap-4">
          <div className="p-3 bg-primary-500/10 rounded-lg">
            <Calendar className="w-6 h-6 text-primary-400" />
          </div>
          <div>
            <h3 className="text-lg font-medium text-gray-100">Historical Analytics</h3>
            <p className="text-sm text-gray-400 mt-1">
              Full historical analytics including equity curves, win/loss distribution, and performance 
              by session will be available in a future update. Currently showing real-time metrics 
              from the backend state.
            </p>
            <div className="mt-4 flex gap-2">
              <Badge variant="info" size="sm">Equity Curve</Badge>
              <Badge variant="info" size="sm">Win/Loss Distribution</Badge>
              <Badge variant="info" size="sm">Session Performance</Badge>
              <Badge variant="info" size="sm">Calendar Heatmap</Badge>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}

interface StatBoxProps {
  title: string;
  value: number;
  subtitle: string;
  icon: React.ElementType;
}

function StatBox({ title, value, subtitle, icon: Icon }: StatBoxProps) {
  return (
    <div className="bg-surface-card rounded-lg border border-gray-700/50 p-4">
      <div className="flex items-center justify-between mb-2">
        <span className="text-xs text-gray-400 uppercase tracking-wider">{title}</span>
        <Icon className="w-4 h-4 text-primary-400" />
      </div>
      <div className="text-2xl font-bold text-gray-100">{value}</div>
      <p className="text-xs text-gray-500 mt-1">{subtitle}</p>
    </div>
  );
}

interface MetricCardProps {
  label: string;
  value: string;
  description: string;
}

function MetricCard({ label, value, description }: MetricCardProps) {
  return (
    <div className="bg-gray-800/50 rounded-lg p-4 text-center">
      <div className="text-xs text-gray-400 uppercase tracking-wider">{label}</div>
      <div className="text-xl font-bold text-gray-100 mt-1">{value}</div>
      <div className="text-xs text-gray-500 mt-1">{description}</div>
    </div>
  );
}

function getBlockerColor(name: string): string {
  const colors: Record<string, string> = {
    'ABOVE_EMA': '#f59e0b',
    'TREND15M_BLOCK': '#8b5cf6',
    'DEV_LT_THR': '#3b82f6',
    'RSI': '#10b981',
    'VPIN': '#ef4444',
    'SPREAD': '#f97316',
    'DEPTH': '#06b6d4',
    'FLOW': '#ec4899',
    'WARMUP': '#6b7280',
    'PAUSED': '#374151',
  };
  return colors[name] || '#6b7280';
}
