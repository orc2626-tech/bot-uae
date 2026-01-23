import { useAppState } from '../hooks/useAppState';
import { LoadingPage } from '../components/common/Loading';
import { TradingControls, HoldingSettings, DiagnosticsPanel } from '../components/settings';
import { Card } from '../components/common/Card';
import { Badge } from '../components/common/Badge';
import { Server, Globe } from 'lucide-react';

export function Settings() {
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

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-bold text-gray-100">Settings</h1>
        <p className="text-gray-400 text-sm mt-1">
          Configuration and system controls
        </p>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
        <TradingControls />
        <HoldingSettings />
        <DiagnosticsPanel />
      </div>

      <Card title="API Configuration" subtitle="Backend connection settings">
        <div className="space-y-4">
          <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
            <ConfigItem
              icon={Server}
              label="REST API"
              value="http://localhost:8080"
              status="connected"
            />
            <ConfigItem
              icon={Globe}
              label="WebSocket"
              value="ws://localhost:8080/ws/state"
              status={data.diagnostics?.market_ws_connected ? 'connected' : 'disconnected'}
            />
          </div>

          <div className="border-t border-gray-700/50 pt-4">
            <h4 className="text-xs font-medium text-gray-400 uppercase tracking-wider mb-3">
              Available Endpoints
            </h4>
            <div className="grid grid-cols-1 md:grid-cols-2 gap-2 text-sm">
              <EndpointRow method="GET" path="/api/state" description="Full bot state" />
              <EndpointRow method="GET" path="/api/ping" description="Health check" />
              <EndpointRow method="POST" path="/api/control/pause" description="Pause trading" />
              <EndpointRow method="POST" path="/api/control/resume" description="Resume trading" />
              <EndpointRow method="POST" path="/api/control/kill" description="Kill switch" />
              <EndpointRow method="POST" path="/api/control/runtime" description="Update runtime" />
              <EndpointRow method="POST" path="/api/control/holding" description="Update holding settings" />
              <EndpointRow method="POST" path="/api/control/adopt" description="Adopt position" />
              <EndpointRow method="POST" path="/api/control/close" description="Close position" />
              <EndpointRow method="POST" path="/api/control/forget" description="Forget position" />
              <EndpointRow method="POST" path="/api/control/reconcile" description="Trigger reconcile" />
              <EndpointRow method="POST" path="/api/control/panic" description="Emergency panic" />
            </div>
          </div>
        </div>
      </Card>

      <Card title="Runtime Configuration" subtitle="Current bot settings">
        <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
          <RuntimeSetting
            label="Max Trades/Day"
            value={data.runtime.max_trades_per_day}
          />
          <RuntimeSetting
            label="Max Positions"
            value={data.runtime.max_open_positions}
          />
          <RuntimeSetting
            label="Entry Cooldown"
            value={`${data.runtime.min_seconds_between_entries}s`}
          />
          <RuntimeSetting
            label="Warmup Ticks"
            value={data.runtime.warmup_ticks_required}
          />
        </div>
      </Card>

      <Card title="About" subtitle="AURORA Spot Nexus Dashboard v2">
        <div className="space-y-4">
          <p className="text-sm text-gray-400">
            Professional algorithmic trading dashboard for Binance Spot markets. 
            This dashboard connects to the Rust backend via REST API and WebSocket 
            for real-time updates.
          </p>
          <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
            <AboutItem label="Version" value="2.0.0" />
            <AboutItem label="Framework" value="React 18" />
            <AboutItem label="Build" value="Vite 5" />
            <AboutItem label="Styling" value="Tailwind CSS" />
          </div>
          <div className="border-t border-gray-700/50 pt-4">
            <h4 className="text-xs font-medium text-gray-400 uppercase tracking-wider mb-2">
              Key Features
            </h4>
            <div className="flex flex-wrap gap-2">
              <Badge variant="info" size="sm">Order Flow Analysis</Badge>
              <Badge variant="info" size="sm">Session-Based Trading</Badge>
              <Badge variant="info" size="sm">Risk Management</Badge>
              <Badge variant="info" size="sm">Real-time Updates</Badge>
              <Badge variant="info" size="sm">Dark Mode</Badge>
              <Badge variant="info" size="sm">Responsive Design</Badge>
            </div>
          </div>
        </div>
      </Card>
    </div>
  );
}

interface ConfigItemProps {
  icon: React.ElementType;
  label: string;
  value: string;
  status: 'connected' | 'disconnected';
}

function ConfigItem({ icon: Icon, label, value, status }: ConfigItemProps) {
  return (
    <div className="bg-gray-800/50 rounded-lg p-4">
      <div className="flex items-center justify-between mb-2">
        <div className="flex items-center gap-2">
          <Icon className="w-4 h-4 text-gray-400" />
          <span className="text-sm text-gray-400">{label}</span>
        </div>
        <Badge
          variant={status === 'connected' ? 'success' : 'danger'}
          size="sm"
          dot
        >
          {status === 'connected' ? 'Connected' : 'Disconnected'}
        </Badge>
      </div>
      <code className="text-sm text-gray-200 font-mono">{value}</code>
    </div>
  );
}

interface EndpointRowProps {
  method: 'GET' | 'POST';
  path: string;
  description: string;
}

function EndpointRow({ method, path, description }: EndpointRowProps) {
  return (
    <div className="flex items-center gap-2 py-1">
      <Badge
        variant={method === 'GET' ? 'info' : 'warning'}
        size="sm"
      >
        {method}
      </Badge>
      <code className="text-xs text-gray-300 font-mono">{path}</code>
      <span className="text-xs text-gray-500">- {description}</span>
    </div>
  );
}

interface RuntimeSettingProps {
  label: string;
  value: string | number;
}

function RuntimeSetting({ label, value }: RuntimeSettingProps) {
  return (
    <div className="bg-gray-800/50 rounded-lg p-3 text-center">
      <div className="text-xs text-gray-500 uppercase tracking-wider">{label}</div>
      <div className="text-lg font-bold text-gray-100 mt-1">{value}</div>
    </div>
  );
}

interface AboutItemProps {
  label: string;
  value: string;
}

function AboutItem({ label, value }: AboutItemProps) {
  return (
    <div className="text-center">
      <div className="text-xs text-gray-500">{label}</div>
      <div className="text-sm font-medium text-gray-300">{value}</div>
    </div>
  );
}
