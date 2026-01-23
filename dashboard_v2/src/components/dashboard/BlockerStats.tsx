import { useAppState } from '../../hooks/useAppState';
import { Card } from '../common/Card';
import { BarChart, Bar, XAxis, YAxis, Tooltip, ResponsiveContainer, Cell } from 'recharts';

export function BlockerStats() {
  const { data } = useAppState();
  const blockerCounts = data?.diagnostics?.blocker_counts_60m ?? {};

  const chartData = Object.entries(blockerCounts)
    .map(([name, count]) => ({ name: formatBlockerName(name), count, fullName: name }))
    .sort((a, b) => b.count - a.count)
    .slice(0, 8);

  if (chartData.length === 0) {
    return (
      <Card title="Blocker Distribution" subtitle="Last 60 minutes">
        <div className="flex items-center justify-center h-48 text-gray-500 text-sm">
          No blocker data available
        </div>
      </Card>
    );
  }

  return (
    <Card title="Blocker Distribution" subtitle="Last 60 minutes">
      <div className="h-48">
        <ResponsiveContainer width="100%" height="100%">
          <BarChart data={chartData} layout="vertical" margin={{ left: 0, right: 10 }}>
            <XAxis type="number" hide />
            <YAxis
              type="category"
              dataKey="name"
              width={80}
              tick={{ fill: '#9ca3af', fontSize: 11 }}
              axisLine={false}
              tickLine={false}
            />
            <Tooltip
              content={({ active, payload }) => {
                if (active && payload && payload.length) {
                  const data = payload[0].payload;
                  return (
                    <div className="bg-surface-card border border-gray-700 rounded-lg px-3 py-2 shadow-lg">
                      <p className="text-xs text-gray-400">{data.fullName}</p>
                      <p className="text-sm font-medium text-gray-100">{data.count} blocks</p>
                    </div>
                  );
                }
                return null;
              }}
            />
            <Bar dataKey="count" radius={[0, 4, 4, 0]}>
              {chartData.map((entry, index) => (
                <Cell
                  key={`cell-${index}`}
                  fill={getBlockerColor(entry.fullName)}
                />
              ))}
            </Bar>
          </BarChart>
        </ResponsiveContainer>
      </div>
    </Card>
  );
}

function formatBlockerName(name: string): string {
  const map: Record<string, string> = {
    'ABOVE_EMA': 'Above EMA',
    'TREND15M_BLOCK': 'Trend 15m',
    'DEV_LT_THR': 'Dev < Thr',
    'RSI': 'RSI',
    'VPIN': 'VPIN',
    'SPREAD': 'Spread',
    'SPREAD_BLOCKED': 'Spread',
    'DEPTH': 'Depth',
    'FLOW': 'Flow',
    'WARMUP': 'Warmup',
    'PAUSED': 'Paused',
    'KILL_SWITCH': 'Kill Switch',
    'SESSION_BLOCKED': 'Session',
    'RISK_BLOCKED': 'Risk',
    'DAILY_CAP_REACHED': 'Daily Cap',
    'SYMBOL_CAP_REACHED': 'Symbol Cap',
    'ENTRY_COOLDOWN': 'Cooldown',
    'MIN_ENTRY_GAP': 'Entry Gap',
    'ORDER_FLOW_TOXIC': 'Toxic Flow',
  };
  return map[name] || name.slice(0, 12);
}

function getBlockerColor(name: string): string {
  const colors: Record<string, string> = {
    'ABOVE_EMA': '#f59e0b',
    'TREND15M_BLOCK': '#8b5cf6',
    'DEV_LT_THR': '#3b82f6',
    'RSI': '#10b981',
    'VPIN': '#ef4444',
    'SPREAD': '#f97316',
    'SPREAD_BLOCKED': '#f97316',
    'DEPTH': '#06b6d4',
    'FLOW': '#ec4899',
    'WARMUP': '#6b7280',
    'PAUSED': '#374151',
    'KILL_SWITCH': '#dc2626',
    'SESSION_BLOCKED': '#a855f7',
    'RISK_BLOCKED': '#ef4444',
    'DAILY_CAP_REACHED': '#f59e0b',
    'SYMBOL_CAP_REACHED': '#eab308',
    'ENTRY_COOLDOWN': '#06b6d4',
    'MIN_ENTRY_GAP': '#14b8a6',
    'ORDER_FLOW_TOXIC': '#f43f5e',
  };
  return colors[name] || '#6b7280';
}
