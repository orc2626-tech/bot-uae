import { NavLink } from 'react-router-dom';
import {
  LayoutDashboard,
  Activity,
  History,
  BarChart3,
  Shield,
  Settings,
  Zap,
} from 'lucide-react';
import clsx from 'clsx';

const navigation = [
  { name: 'Dashboard', href: '/', icon: LayoutDashboard },
  { name: 'Live Trading', href: '/live', icon: Activity },
  { name: 'Order Flow', href: '/orderflow', icon: Zap },
  { name: 'Trade History', href: '/history', icon: History },
  { name: 'Analytics', href: '/analytics', icon: BarChart3 },
  { name: 'Risk Monitor', href: '/risk', icon: Shield },
  { name: 'Settings', href: '/settings', icon: Settings },
];

export function Sidebar() {
  return (
    <aside className="fixed inset-y-0 left-0 w-64 bg-surface-card border-r border-gray-700/50 flex flex-col z-40">
      <div className="flex items-center gap-3 px-6 py-5 border-b border-gray-700/50">
        <div className="w-10 h-10 rounded-lg bg-gradient-to-br from-primary-500 to-primary-700 flex items-center justify-center">
          <Zap className="w-6 h-6 text-white" />
        </div>
        <div>
          <h1 className="text-lg font-bold text-white">AURORA</h1>
          <p className="text-xs text-gray-400">Spot Nexus v2</p>
        </div>
      </div>

      <nav className="flex-1 px-3 py-4 space-y-1 overflow-y-auto scrollbar-thin">
        {navigation.map((item) => (
          <NavLink
            key={item.name}
            to={item.href}
            className={({ isActive }) =>
              clsx(
                'flex items-center gap-3 px-3 py-2.5 rounded-lg text-sm font-medium transition-colors',
                isActive
                  ? 'bg-primary-500/20 text-primary-400 border border-primary-500/30'
                  : 'text-gray-400 hover:text-gray-100 hover:bg-surface-hover'
              )
            }
          >
            <item.icon className="w-5 h-5" />
            {item.name}
          </NavLink>
        ))}
      </nav>

      <div className="px-4 py-4 border-t border-gray-700/50">
        <div className="text-xs text-gray-500 text-center">
          Dashboard v2.0.0
        </div>
      </div>
    </aside>
  );
}
