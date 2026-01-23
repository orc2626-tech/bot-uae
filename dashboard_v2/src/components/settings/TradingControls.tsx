import { useState } from 'react';
import { useAppState } from '../../hooks/useAppState';
import { usePauseBot, useResumeBot, useKillBot, useReconcile } from '../../hooks/useControls';
import { Card } from '../common/Card';
import { Button } from '../common/Button';
import { Badge } from '../common/Badge';
import { Play, Pause, Power, RefreshCw, AlertTriangle, Shield } from 'lucide-react';

export function TradingControls() {
  const { data } = useAppState();
  const runtime = data?.runtime;

  const pauseMutation = usePauseBot();
  const resumeMutation = useResumeBot();
  const killMutation = useKillBot();
  const reconcileMutation = useReconcile();

  const [showKillConfirm, setShowKillConfirm] = useState(false);

  const handlePauseResume = () => {
    if (runtime?.paused) {
      resumeMutation.mutate();
    } else {
      pauseMutation.mutate();
    }
  };

  const handleKill = () => {
    if (showKillConfirm) {
      killMutation.mutate();
      setShowKillConfirm(false);
    } else {
      setShowKillConfirm(true);
    }
  };

  return (
    <Card title="Trading Controls" subtitle="Runtime management">
      <div className="space-y-4">
        <div className="grid grid-cols-2 gap-3">
          <Button
            variant={runtime?.paused ? 'success' : 'warning'}
            onClick={handlePauseResume}
            loading={pauseMutation.isPending || resumeMutation.isPending}
            icon={runtime?.paused ? <Play className="w-4 h-4" /> : <Pause className="w-4 h-4" />}
            className="w-full"
          >
            {runtime?.paused ? 'Resume' : 'Pause'}
          </Button>

          <Button
            variant="secondary"
            onClick={() => reconcileMutation.mutate()}
            loading={reconcileMutation.isPending}
            icon={<RefreshCw className="w-4 h-4" />}
            className="w-full"
          >
            Reconcile
          </Button>
        </div>

        <div className="border-t border-gray-700/50 pt-4">
          <h4 className="text-xs font-medium text-gray-400 uppercase tracking-wider mb-3">
            Danger Zone
          </h4>

          {showKillConfirm ? (
            <div className="bg-loss/10 border border-loss/30 rounded-lg p-3">
              <div className="flex items-center gap-2 text-loss mb-2">
                <AlertTriangle className="w-4 h-4" />
                <span className="text-sm font-medium">Confirm Kill Switch</span>
              </div>
              <p className="text-xs text-gray-400 mb-3">
                This will activate the kill switch. The bot will stop all trading and require a restart to clear.
              </p>
              <div className="flex gap-2">
                <Button
                  variant="danger"
                  size="sm"
                  onClick={handleKill}
                  loading={killMutation.isPending}
                >
                  Confirm Kill
                </Button>
                <Button
                  variant="ghost"
                  size="sm"
                  onClick={() => setShowKillConfirm(false)}
                >
                  Cancel
                </Button>
              </div>
            </div>
          ) : (
            <Button
              variant="danger"
              onClick={handleKill}
              icon={<Power className="w-4 h-4" />}
              className="w-full"
              disabled={runtime?.kill_switch}
            >
              {runtime?.kill_switch ? 'Kill Switch Active' : 'Activate Kill Switch'}
            </Button>
          )}
        </div>

        <div className="border-t border-gray-700/50 pt-4">
          <h4 className="text-xs font-medium text-gray-400 uppercase tracking-wider mb-3">
            Current Status
          </h4>
          <div className="space-y-2">
            <StatusRow
              label="Trading Mode"
              value={runtime?.dry_run ? 'DRY RUN' : 'LIVE'}
              variant={runtime?.dry_run ? 'info' : 'danger'}
            />
            <StatusRow
              label="Live Armed"
              value={runtime?.live_allowed ? 'YES' : 'NO'}
              variant={runtime?.live_allowed ? 'danger' : 'neutral'}
            />
            <StatusRow
              label="Paused"
              value={runtime?.paused ? 'YES' : 'NO'}
              variant={runtime?.paused ? 'warning' : 'success'}
            />
            <StatusRow
              label="Kill Switch"
              value={runtime?.kill_switch ? 'ACTIVE' : 'OFF'}
              variant={runtime?.kill_switch ? 'danger' : 'success'}
            />
          </div>
        </div>

        {runtime?.live_allowed_reason && (
          <div className="bg-gray-800/50 rounded-lg p-3">
            <div className="flex items-start gap-2">
              <Shield className="w-4 h-4 text-gray-400 mt-0.5" />
              <div>
                <span className="text-xs text-gray-400">Live Status Reason</span>
                <p className="text-sm text-gray-300 mt-0.5">{runtime.live_allowed_reason}</p>
              </div>
            </div>
          </div>
        )}
      </div>
    </Card>
  );
}

interface StatusRowProps {
  label: string;
  value: string;
  variant: 'success' | 'warning' | 'danger' | 'info' | 'neutral';
}

function StatusRow({ label, value, variant }: StatusRowProps) {
  return (
    <div className="flex items-center justify-between">
      <span className="text-sm text-gray-400">{label}</span>
      <Badge variant={variant} size="sm">{value}</Badge>
    </div>
  );
}
