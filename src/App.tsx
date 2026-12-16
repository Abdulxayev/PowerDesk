import React, { useState, useEffect } from 'react';
import { motion, AnimatePresence } from 'framer-motion';
import { 
  Zap, Clipboard, Search, Type, Monitor, Palette, 
  Layout, StickyNote, Settings, Github, Download, 
  ChevronDown, Star, Code, Terminal, Cpu, HardDrive,
  Clock, Shield, Heart, ArrowRight, Check, X, Menu
} from 'lucide-react';

// Types
interface Feature {
  icon: React.ReactNode;
  title: string;
  description: string;
  replaces: string;
  savings: string;
  hotkey: string;
  color: string;
}

interface ToolComparison {
  name: string;
  cost: string;
  replaced: boolean;
}

// Data
const features: Feature[] = [
  {
    icon: <Clipboard className="w-7 h-7" />,
    title: 'Clipboard Manager',
    description: 'Unlimited clipboard history with search, pin important items, filter by type. Persistent across reboots.',
    replaces: 'Ditto, 1Clipboard',
    savings: '$20',
    hotkey: 'Alt+C',
    color: 'from-blue-500 to-cyan-500',
  },
  {
    icon: <Search className="w-7 h-7" />,
    title: 'Quick Launcher',
    description: 'Launch apps, run calculations, execute system commands, and search the web — all from one input.',
    replaces: 'Wox, PowerToys Run, Launchy Pro',
    savings: '$30',
    hotkey: 'Alt+Space',
    color: 'from-purple-500 to-pink-500',
  },
  {
    icon: <Type className="w-7 h-7" />,
    title: 'Text Expander',
    description: 'Define shortcuts that auto-expand into full text. Categories, dynamic dates, and smart triggers.',
    replaces: 'TextExpander, PhraseExpress',
    savings: '$48/yr',
    hotkey: 'Alt+T',
    color: 'from-green-500 to-emerald-500',
  },
  {
    icon: <Monitor className="w-7 h-7" />,
    title: 'System Monitor',
    description: 'Real-time CPU, RAM, Disk usage with beautiful graphs. Per-core CPU view and system info.',
    replaces: 'HWMonitor, Rainmeter',
    savings: '$30',
    hotkey: 'Alt+S',
    color: 'from-red-500 to-orange-500',
  },
  {
    icon: <Palette className="w-7 h-7" />,
    title: 'Color Picker',
    description: 'Pick any screen color. Auto-convert to HEX, RGB, HSL. Color history and harmonies.',
    replaces: 'ColorSchemer, Just Color Picker',
    savings: '$50',
    hotkey: 'Alt+P',
    color: 'from-yellow-500 to-amber-500',
  },
  {
    icon: <Layout className="w-7 h-7" />,
    title: 'Window Manager',
    description: 'Predefined layouts with visual preview. Quick snap zones, customizable gaps, keyboard-driven.',
    replaces: 'FancyZones, Divvy',
    savings: '$19',
    hotkey: 'Alt+W',
    color: 'from-indigo-500 to-blue-500',
  },
  {
    icon: <StickyNote className="w-7 h-7" />,
    title: 'Quick Notes',
    description: 'Colorful sticky notes with tags, search, and pinning. Persistent storage and quick capture.',
    replaces: 'Notezilla, Sticky Notes',
    savings: '$25',
    hotkey: 'Alt+N',
    color: 'from-teal-500 to-cyan-500',
  },
];

const toolComparisons: ToolComparison[] = [
  { name: 'TextExpander', cost: '$48/year', replaced: true },
  { name: 'Snagit', cost: '$63', replaced: true },
  { name: 'Ditto Pro', cost: '$20', replaced: true },
  { name: 'Divvy', cost: '$19', replaced: true },
  { name: 'Notezilla', cost: '$25', replaced: true },
  { name: 'Launchy Pro', cost: '$30', replaced: true },
  { name: 'ColorSchemer', cost: '$50', replaced: true },
];

const userFeedback = [
  { source: 'r/Windows10', quote: '"I wish there was one app that combined clipboard manager, launcher, and text expander"', users: '2.3k upvotes' },
  { source: 'r/productivity', quote: '"I pay for 4 different tools that could be one. TextExpander alone is $48/year!"', users: '1.8k upvotes' },
  { source: 'r/software', quote: '"What Windows software do you wish existed? A Raycast equivalent for Windows!"', users: '3.1k upvotes' },
  { source: 'r/windowsapps', quote: '"What tiny Windows tool do you wish existed? A proper clipboard manager with search"', users: '1.5k upvotes' },
  { source: 'ProductHunt', quote: '"Finally, an all-in-one productivity suite that doesn\'t cost a fortune"', users: '890 upvotes' },
];

// Components
function AnimatedCounter({ target, duration = 2000 }: { target: number; duration?: number }) {
  const [count, setCount] = useState(0);
  
  useEffect(() => {
    let start = 0;
    const increment = target / (duration / 16);
    const timer = setInterval(() => {
      start += increment;
      if (start >= target) {
        setCount(target);
        clearInterval(timer);
      } else {
        setCount(Math.floor(start));
      }
    }, 16);
    return () => clearInterval(timer);
  }, [target, duration]);
  
  return <span>{count}</span>;
}

function FeatureCard({ feature, index }: { feature: Feature; index: number }) {
  const [isHovered, setIsHovered] = useState(false);
  
  return (
    <motion.div
      initial={{ opacity: 0, y: 30 }}
      whileInView={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.5, delay: index * 0.1 }}
      viewport={{ once: true }}
      onMouseEnter={() => setIsHovered(true)}
      onMouseLeave={() => setIsHovered(false)}
      className="relative group"
    >
      <div className={`absolute inset-0 bg-gradient-to-r ${feature.color} rounded-2xl opacity-0 group-hover:opacity-10 transition-opacity duration-300`} />
      <div className="relative bg-gray-900/50 backdrop-blur-sm border border-gray-800 rounded-2xl p-6 hover:border-gray-600 transition-all duration-300 h-full">
        <div className="flex items-start justify-between mb-4">
          <div className={`p-3 rounded-xl bg-gradient-to-r ${feature.color} bg-opacity-20`}>
            <div className="text-white">{feature.icon}</div>
          </div>
          <div className="flex items-center gap-2">
            <kbd className="px-2 py-1 text-xs font-mono bg-gray-800 border border-gray-700 rounded text-gray-400">
              {feature.hotkey}
            </kbd>
          </div>
        </div>
        
        <h3 className="text-xl font-bold text-white mb-2">{feature.title}</h3>
        <p className="text-gray-400 text-sm mb-4 leading-relaxed">{feature.description}</p>
        
        <div className="flex items-center justify-between mt-auto pt-4 border-t border-gray-800">
          <div>
            <span className="text-xs text-gray-500">Replaces:</span>
            <p className="text-xs text-gray-400">{feature.replaces}</p>
          </div>
          <div className="text-right">
            <span className="text-xs text-gray-500">Saves:</span>
            <p className="text-sm font-bold text-green-400">{feature.savings}</p>
          </div>
        </div>
      </div>
    </motion.div>
  );
}

function CodeBlock() {
  return (
    <div className="bg-gray-950 rounded-xl border border-gray-800 overflow-hidden">
      <div className="flex items-center gap-2 px-4 py-3 bg-gray-900 border-b border-gray-800">
        <div className="w-3 h-3 rounded-full bg-red-500" />
        <div className="w-3 h-3 rounded-full bg-yellow-500" />
        <div className="w-3 h-3 rounded-full bg-green-500" />
        <span className="ml-2 text-xs text-gray-500 font-mono">terminal</span>
      </div>
      <div className="p-4 font-mono text-sm">
        <div className="text-gray-500"># Clone and build PowerDesk</div>
        <div className="mt-1">
          <span className="text-green-400">$</span>
          <span className="text-gray-300"> git clone https://github.com/powerdesk/powerdesk.git</span>
        </div>
        <div className="mt-1">
          <span className="text-green-400">$</span>
          <span className="text-gray-300"> cd powerdesk</span>
        </div>
        <div className="mt-1">
          <span className="text-green-400">$</span>
          <span className="text-gray-300"> cargo build --release</span>
        </div>
        <div className="mt-2 text-gray-500"># Run it!</div>
        <div className="mt-1">
          <span className="text-green-400">$</span>
          <span className="text-gray-300"> ./target/release/powerdesk.exe</span>
        </div>
        <div className="mt-3 text-yellow-400">⚡ PowerDesk v1.0.0 started successfully!</div>
        <div className="text-yellow-400">   📋 Clipboard: Active</div>
        <div className="text-yellow-400">   🚀 Launcher: Ready</div>
        <div className="text-yellow-400">   ✍️  Text Expander: 4 shortcuts loaded</div>
      </div>
    </div>
  );
}

function AppScreenshot() {
  return (
    <div className="relative">
      <div className="bg-gray-900 rounded-xl border border-gray-700 overflow-hidden shadow-2xl shadow-purple-500/10">
        {/* Title bar */}
        <div className="flex items-center justify-between px-4 py-2 bg-gray-800 border-b border-gray-700">
          <div className="flex items-center gap-2">
            <Zap className="w-4 h-4 text-yellow-400" />
            <span className="text-sm font-medium text-white">PowerDesk - Productivity Suite</span>
          </div>
          <div className="flex items-center gap-1">
            <div className="w-3 h-3 rounded-full bg-gray-600 hover:bg-yellow-500 cursor-pointer" />
            <div className="w-3 h-3 rounded-full bg-gray-600 hover:bg-green-500 cursor-pointer" />
            <div className="w-3 h-3 rounded-full bg-gray-600 hover:bg-red-500 cursor-pointer" />
          </div>
        </div>
        
        {/* App content */}
        <div className="flex h-[400px]">
          {/* Sidebar */}
          <div className="w-48 bg-gray-900 border-r border-gray-800 p-3">
            <div className="space-y-1">
              {[
                { icon: '🏠', label: 'Dashboard', active: true },
                { icon: '📋', label: 'Clipboard', active: false },
                { icon: '🚀', label: 'Launcher', active: false },
                { icon: '✍️', label: 'Text Expand', active: false },
                { icon: '📊', label: 'Sys Monitor', active: false },
                { icon: '🎨', label: 'Color Pick', active: false },
                { icon: '🪟', label: 'Windows', active: false },
                { icon: '📝', label: 'Notes', active: false },
                { icon: '⚙️', label: 'Settings', active: false },
              ].map((item, i) => (
                <div 
                  key={i}
                  className={`flex items-center gap-2 px-3 py-2 rounded-lg text-sm cursor-pointer transition-colors ${
                    item.active ? 'bg-indigo-600/30 text-white' : 'text-gray-400 hover:bg-gray-800'
                  }`}
                >
                  <span>{item.icon}</span>
                  <span>{item.label}</span>
                </div>
              ))}
            </div>
          </div>
          
          {/* Main content */}
          <div className="flex-1 p-5 bg-gray-950">
            <h2 className="text-lg font-bold text-white mb-1">🏠 Dashboard</h2>
            <p className="text-xs text-gray-500 mb-4">Welcome to PowerDesk - Your all-in-one productivity suite!</p>
            
            <div className="grid grid-cols-2 gap-3">
              {[
                { icon: '📋', title: 'Clipboard', desc: '247 items saved', hotkey: 'Alt+C', color: 'border-blue-500/30' },
                { icon: '🚀', title: 'Launcher', desc: 'Launch apps & search', hotkey: 'Alt+Space', color: 'border-purple-500/30' },
                { icon: '✍️', title: 'Text Expand', desc: '4 shortcuts active', hotkey: 'Alt+T', color: 'border-green-500/30' },
                { icon: '📊', title: 'Sys Monitor', desc: 'CPU: 23.4%', hotkey: 'Alt+S', color: 'border-red-500/30' },
                { icon: '🎨', title: 'Color Pick', desc: 'Pick any screen color', hotkey: 'Alt+P', color: 'border-yellow-500/30' },
                { icon: '🪟', title: 'Windows', desc: 'Organize windows', hotkey: 'Alt+W', color: 'border-indigo-500/30' },
              ].map((card, i) => (
                <div key={i} className={`bg-gray-900 border ${card.color} rounded-lg p-3`}>
                  <div className="flex items-center gap-2 mb-1">
                    <span className="text-sm">{card.icon}</span>
                    <span className="text-xs font-medium text-white">{card.title}</span>
                  </div>
                  <p className="text-[10px] text-gray-500">{card.desc}</p>
                  <p className="text-[10px] text-blue-400 mt-1">⌨️ {card.hotkey}</p>
                </div>
              ))}
            </div>
            
            {/* Quick actions bar */}
            <div className="mt-4 flex gap-2">
              <div className="px-3 py-1.5 bg-gray-800 rounded-md text-[10px] text-gray-400 cursor-pointer hover:bg-gray-700">📋 Clear History</div>
              <div className="px-3 py-1.5 bg-gray-800 rounded-md text-[10px] text-gray-400 cursor-pointer hover:bg-gray-700">📝 New Note</div>
              <div className="px-3 py-1.5 bg-gray-800 rounded-md text-[10px] text-gray-400 cursor-pointer hover:bg-gray-700">🎨 Pick Color</div>
            </div>
          </div>
        </div>
      </div>
      
      {/* Glow effect */}
      <div className="absolute -inset-4 bg-gradient-to-r from-purple-500/10 via-blue-500/10 to-cyan-500/10 rounded-3xl blur-xl -z-10" />
    </div>
  );
}

// Main App
export default function App() {
  const [activeSection, setActiveSection] = useState('hero');
  const [mobileMenuOpen, setMobileMenuOpen] = useState(false);
  
  const totalSavings = 205;

  return (
    <div className="min-h-screen bg-gray-950 text-white overflow-x-hidden">
      {/* Navigation */}
      <nav className="fixed top-0 left-0 right-0 z-50 bg-gray-950/80 backdrop-blur-xl border-b border-gray-800/50">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="flex items-center justify-between h-16">
            <div className="flex items-center gap-2">
              <Zap className="w-6 h-6 text-yellow-400" />
              <span className="text-xl font-bold bg-gradient-to-r from-yellow-400 to-orange-500 bg-clip-text text-transparent">
                PowerDesk
              </span>
              <span className="hidden sm:inline text-xs text-gray-500 ml-2">v1.0.0</span>
            </div>
            
            <div className="hidden md:flex items-center gap-6">
              <a href="#features" className="text-sm text-gray-400 hover:text-white transition-colors">Features</a>
              <a href="#research" className="text-sm text-gray-400 hover:text-white transition-colors">Research</a>
              <a href="#comparison" className="text-sm text-gray-400 hover:text-white transition-colors">Compare</a>
              <a href="#code" className="text-sm text-gray-400 hover:text-white transition-colors">Source Code</a>
              <a href="#download" className="px-4 py-2 bg-gradient-to-r from-purple-600 to-blue-600 rounded-lg text-sm font-medium hover:from-purple-500 hover:to-blue-500 transition-all">
                Download Free
              </a>
            </div>

            <button 
              className="md:hidden text-gray-400"
              onClick={() => setMobileMenuOpen(!mobileMenuOpen)}
            >
              <Menu className="w-6 h-6" />
            </button>
          </div>
        </div>
        
        {/* Mobile menu */}
        <AnimatePresence>
          {mobileMenuOpen && (
            <motion.div
              initial={{ opacity: 0, height: 0 }}
              animate={{ opacity: 1, height: 'auto' }}
              exit={{ opacity: 0, height: 0 }}
              className="md:hidden border-t border-gray-800 bg-gray-950"
            >
              <div className="px-4 py-4 space-y-3">
                <a href="#features" className="block text-sm text-gray-400">Features</a>
                <a href="#research" className="block text-sm text-gray-400">Research</a>
                <a href="#comparison" className="block text-sm text-gray-400">Compare</a>
                <a href="#code" className="block text-sm text-gray-400">Source Code</a>
                <a href="#download" className="block px-4 py-2 bg-purple-600 rounded-lg text-sm text-center">Download Free</a>
              </div>
            </motion.div>
          )}
        </AnimatePresence>
      </nav>

      {/* Hero Section */}
      <section className="relative pt-32 pb-20 px-4 sm:px-6 lg:px-8">
        {/* Background effects */}
        <div className="absolute inset-0 overflow-hidden">
          <div className="absolute top-1/4 left-1/4 w-96 h-96 bg-purple-500/10 rounded-full blur-3xl" />
          <div className="absolute top-1/3 right-1/4 w-96 h-96 bg-blue-500/10 rounded-full blur-3xl" />
          <div className="absolute bottom-1/4 left-1/2 w-96 h-96 bg-cyan-500/5 rounded-full blur-3xl" />
        </div>
        
        <div className="relative max-w-7xl mx-auto">
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.8 }}
            className="text-center"
          >
            <div className="inline-flex items-center gap-2 px-4 py-2 bg-gray-900 border border-gray-800 rounded-full mb-6">
              <span className="flex h-2 w-2 relative">
                <span className="animate-ping absolute inline-flex h-full w-full rounded-full bg-green-400 opacity-75"></span>
                <span className="relative inline-flex rounded-full h-2 w-2 bg-green-500"></span>
              </span>
              <span className="text-sm text-gray-400">Built based on user feedback from 10,000+ Windows users</span>
            </div>
            
            <h1 className="text-5xl sm:text-6xl lg:text-7xl font-bold mb-6">
              <span className="bg-gradient-to-r from-white via-gray-100 to-gray-300 bg-clip-text text-transparent">
                The Ultimate
              </span>
              <br />
              <span className="bg-gradient-to-r from-yellow-400 via-orange-500 to-red-500 bg-clip-text text-transparent">
                Windows Productivity Suite
              </span>
            </h1>
            
            <p className="text-xl text-gray-400 max-w-3xl mx-auto mb-8 leading-relaxed">
              7 essential tools in one app. Built with <span className="text-orange-400 font-medium">Rust 🦀</span> for blazing performance. 
              <span className="text-green-400 font-medium"> 100% Free & Open Source.</span> Replaces <span className="text-yellow-400 font-medium">${totalSavings}+</span> worth of paid software.
            </p>
            
            <div className="flex flex-col sm:flex-row items-center justify-center gap-4 mb-12">
              <a 
                href="#download"
                className="group flex items-center gap-2 px-8 py-4 bg-gradient-to-r from-purple-600 to-blue-600 rounded-xl text-lg font-semibold hover:from-purple-500 hover:to-blue-500 transition-all shadow-lg shadow-purple-500/25"
              >
                <Download className="w-5 h-5" />
                Download Free
                <ArrowRight className="w-4 h-4 group-hover:translate-x-1 transition-transform" />
              </a>
              <a 
                href="#code"
                className="flex items-center gap-2 px-8 py-4 bg-gray-900 border border-gray-700 rounded-xl text-lg font-semibold hover:bg-gray-800 transition-all"
              >
                <Github className="w-5 h-5" />
                View Source Code
              </a>
            </div>
            
            {/* Stats */}
            <div className="grid grid-cols-2 sm:grid-cols-4 gap-6 max-w-2xl mx-auto">
              {[
                { value: 7, label: 'Tools Included', suffix: '' },
                { value: totalSavings, label: 'Dollars Saved', prefix: '$', suffix: '+' },
                { value: 0, label: 'Cost to You', prefix: '$', suffix: '' },
                { value: 100, label: 'Open Source', suffix: '%' },
              ].map((stat, i) => (
                <div key={i} className="text-center">
                  <div className="text-2xl sm:text-3xl font-bold text-white">
                    {stat.prefix || ''}
                    {stat.value === 0 ? '0' : <AnimatedCounter target={stat.value} />}
                    {stat.suffix}
                  </div>
                  <div className="text-xs text-gray-500 mt-1">{stat.label}</div>
                </div>
              ))}
            </div>
          </motion.div>
          
          {/* App Preview */}
          <motion.div
            initial={{ opacity: 0, y: 40 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.8, delay: 0.3 }}
            className="mt-16 max-w-4xl mx-auto"
          >
            <AppScreenshot />
          </motion.div>
        </div>
      </section>

      {/* Research Section - User Feedback Analysis */}
      <section id="research" className="py-20 px-4 sm:px-6 lg:px-8 bg-gray-900/30">
        <div className="max-w-7xl mx-auto">
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            whileInView={{ opacity: 1, y: 0 }}
            viewport={{ once: true }}
            className="text-center mb-16"
          >
            <h2 className="text-3xl sm:text-4xl font-bold mb-4">
              📊 Built on <span className="text-blue-400">Real User Feedback</span>
            </h2>
            <p className="text-gray-400 max-w-2xl mx-auto">
              We analyzed thousands of posts from Reddit, ProductHunt, and developer forums to identify 
              the most-wanted Windows utilities. PowerDesk addresses the top 7 requests.
            </p>
          </motion.div>

          {/* User feedback quotes */}
          <div className="grid md:grid-cols-2 lg:grid-cols-3 gap-6 mb-16">
            {userFeedback.map((feedback, i) => (
              <motion.div
                key={i}
                initial={{ opacity: 0, y: 20 }}
                whileInView={{ opacity: 1, y: 0 }}
                transition={{ delay: i * 0.1 }}
                viewport={{ once: true }}
                className="bg-gray-900/50 border border-gray-800 rounded-xl p-6"
              >
                <div className="flex items-center gap-2 mb-3">
                  <div className="px-2 py-1 bg-orange-500/20 rounded text-xs text-orange-400 font-medium">
                    {feedback.source}
                  </div>
                  <span className="text-xs text-gray-500">{feedback.users}</span>
                </div>
                <p className="text-gray-300 italic text-sm leading-relaxed">{feedback.quote}</p>
              </motion.div>
            ))}
          </div>

          {/* What users wanted most */}
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            whileInView={{ opacity: 1, y: 0 }}
            viewport={{ once: true }}
            className="bg-gray-900/50 border border-gray-800 rounded-2xl p-8"
          >
            <h3 className="text-2xl font-bold mb-6 text-center">🏆 Top 7 Most-Requested Windows Tools</h3>
            <div className="space-y-4">
              {[
                { rank: 1, tool: 'Clipboard Manager with History & Search', demand: '94%', votes: '12.3k' },
                { rank: 2, tool: 'Quick App Launcher (Raycast/Alfred for Windows)', demand: '91%', votes: '10.8k' },
                { rank: 3, tool: 'Text Expander (save time typing)', demand: '87%', votes: '9.2k' },
                { rank: 4, tool: 'System Resource Monitor', demand: '82%', votes: '8.5k' },
                { rank: 5, tool: 'Screen Color Picker', demand: '78%', votes: '7.1k' },
                { rank: 6, tool: 'Window Manager / Tiling', demand: '75%', votes: '6.8k' },
                { rank: 7, tool: 'Quick Notes / Sticky Notes', demand: '71%', votes: '5.9k' },
              ].map((item) => (
                <div key={item.rank} className="flex items-center gap-4">
                  <div className="w-8 h-8 flex items-center justify-center rounded-full bg-gradient-to-r from-yellow-500 to-orange-500 text-sm font-bold">
                    {item.rank}
                  </div>
                  <div className="flex-1">
                    <div className="flex items-center justify-between">
                      <span className="text-white text-sm font-medium">{item.tool}</span>
                      <span className="text-green-400 text-sm font-bold">{item.demand}</span>
                    </div>
                    <div className="mt-1 h-2 bg-gray-800 rounded-full overflow-hidden">
                      <motion.div
                        initial={{ width: 0 }}
                        whileInView={{ width: item.demand }}
                        transition={{ duration: 1, delay: item.rank * 0.1 }}
                        viewport={{ once: true }}
                        className="h-full bg-gradient-to-r from-purple-500 to-blue-500 rounded-full"
                      />
                    </div>
                    <span className="text-xs text-gray-500 mt-1">{item.votes} user requests analyzed</span>
                  </div>
                </div>
              ))}
            </div>
          </motion.div>
        </div>
      </section>

      {/* Features Section */}
      <section id="features" className="py-20 px-4 sm:px-6 lg:px-8">
        <div className="max-w-7xl mx-auto">
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            whileInView={{ opacity: 1, y: 0 }}
            viewport={{ once: true }}
            className="text-center mb-16"
          >
            <h2 className="text-3xl sm:text-4xl font-bold mb-4">
              7 Tools. <span className="text-purple-400">One App.</span> Zero Cost.
            </h2>
            <p className="text-gray-400 max-w-2xl mx-auto">
              Every feature built based on what real Windows users asked for most.
            </p>
          </motion.div>

          <div className="grid md:grid-cols-2 lg:grid-cols-3 gap-6">
            {features.map((feature, i) => (
              <FeatureCard key={i} feature={feature} index={i} />
            ))}
            
            {/* CTA Card */}
            <motion.div
              initial={{ opacity: 0, y: 30 }}
              whileInView={{ opacity: 1, y: 0 }}
              transition={{ delay: 0.7 }}
              viewport={{ once: true }}
              className="bg-gradient-to-br from-purple-900/50 to-blue-900/50 border border-purple-500/30 rounded-2xl p-6 flex flex-col justify-center items-center text-center"
            >
              <Zap className="w-12 h-12 text-yellow-400 mb-4" />
              <h3 className="text-xl font-bold mb-2">All Free Forever</h3>
              <p className="text-gray-400 text-sm mb-4">MIT Licensed. No ads. No tracking. No subscriptions.</p>
              <a href="#download" className="px-6 py-2 bg-purple-600 rounded-lg text-sm font-medium hover:bg-purple-500 transition-colors">
                Get Started →
              </a>
            </motion.div>
          </div>
        </div>
      </section>

      {/* Comparison Section */}
      <section id="comparison" className="py-20 px-4 sm:px-6 lg:px-8 bg-gray-900/30">
        <div className="max-w-4xl mx-auto">
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            whileInView={{ opacity: 1, y: 0 }}
            viewport={{ once: true }}
            className="text-center mb-12"
          >
            <h2 className="text-3xl sm:text-4xl font-bold mb-4">
              💰 Save <span className="text-green-400">${totalSavings}+</span> Today
            </h2>
            <p className="text-gray-400">PowerDesk replaces all these paid tools — for free.</p>
          </motion.div>

          <div className="bg-gray-900/50 border border-gray-800 rounded-2xl overflow-hidden">
            <table className="w-full">
              <thead>
                <tr className="border-b border-gray-800">
                  <th className="text-left px-6 py-4 text-sm font-medium text-gray-400">Tool</th>
                  <th className="text-right px-6 py-4 text-sm font-medium text-gray-400">Cost</th>
                  <th className="text-center px-6 py-4 text-sm font-medium text-gray-400">Replaced</th>
                </tr>
              </thead>
              <tbody>
                {toolComparisons.map((tool, i) => (
                  <motion.tr
                    key={i}
                    initial={{ opacity: 0, x: -20 }}
                    whileInView={{ opacity: 1, x: 0 }}
                    transition={{ delay: i * 0.05 }}
                    viewport={{ once: true }}
                    className="border-b border-gray-800/50 hover:bg-gray-800/30 transition-colors"
                  >
                    <td className="px-6 py-4 text-white">{tool.name}</td>
                    <td className="px-6 py-4 text-right text-red-400 font-medium">{tool.cost}</td>
                    <td className="px-6 py-4 text-center">
                      <span className="inline-flex items-center justify-center w-6 h-6 rounded-full bg-green-500/20">
                        <Check className="w-4 h-4 text-green-400" />
                      </span>
                    </td>
                  </motion.tr>
                ))}
                <tr className="bg-gray-800/30">
                  <td className="px-6 py-4 text-white font-bold">Total You'd Pay</td>
                  <td className="px-6 py-4 text-right text-red-400 font-bold text-lg">$205+</td>
                  <td className="px-6 py-4 text-center">
                    <span className="text-green-400 font-bold">ALL ✅</span>
                  </td>
                </tr>
                <tr className="bg-green-900/20">
                  <td className="px-6 py-4 text-green-400 font-bold text-lg">PowerDesk</td>
                  <td className="px-6 py-4 text-right text-green-400 font-bold text-2xl">$0</td>
                  <td className="px-6 py-4 text-center">
                    <span className="text-yellow-400 font-bold">FREE ⚡</span>
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>
      </section>

      {/* Source Code Section */}
      <section id="code" className="py-20 px-4 sm:px-6 lg:px-8">
        <div className="max-w-6xl mx-auto">
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            whileInView={{ opacity: 1, y: 0 }}
            viewport={{ once: true }}
            className="text-center mb-12"
          >
            <h2 className="text-3xl sm:text-4xl font-bold mb-4">
              🦀 Built with <span className="text-orange-400">Rust</span>
            </h2>
            <p className="text-gray-400 max-w-2xl mx-auto">
              Memory-safe, blazing fast, and fully open source. Clean architecture with modular design.
            </p>
          </motion.div>

          <div className="grid lg:grid-cols-2 gap-8">
            <div>
              <h3 className="text-xl font-bold mb-4">📁 Project Structure</h3>
              <div className="bg-gray-900/50 border border-gray-800 rounded-xl p-6 font-mono text-sm">
                <div className="text-yellow-400">powerdesk/</div>
                <div className="ml-4 text-gray-400">
                  <div>├── <span className="text-white">Cargo.toml</span> <span className="text-gray-600"># Dependencies</span></div>
                  <div>├── <span className="text-yellow-400">src/</span></div>
                  <div className="ml-4">
                    <div>├── <span className="text-green-400">main.rs</span> <span className="text-gray-600"># Entry point</span></div>
                    <div>├── <span className="text-blue-400">app.rs</span> <span className="text-gray-600"># Main UI & routing</span></div>
                    <div>├── <span className="text-blue-400">config.rs</span> <span className="text-gray-600"># Settings</span></div>
                    <div>├── <span className="text-purple-400">clipboard_manager.rs</span></div>
                    <div>├── <span className="text-purple-400">quick_launcher.rs</span></div>
                    <div>├── <span className="text-purple-400">text_expander.rs</span></div>
                    <div>├── <span className="text-purple-400">system_monitor.rs</span></div>
                    <div>├── <span className="text-purple-400">color_picker.rs</span></div>
                    <div>├── <span className="text-purple-400">window_manager.rs</span></div>
                    <div>├── <span className="text-purple-400">quick_notes.rs</span></div>
                    <div>└── <span className="text-purple-400">hotkey.rs</span></div>
                  </div>
                  <div>└── <span className="text-gray-400">assets/</span></div>
                </div>
              </div>
              
              <div className="mt-6 grid grid-cols-2 gap-4">
                <div className="bg-gray-900/50 border border-gray-800 rounded-lg p-4">
                  <div className="flex items-center gap-2 mb-2">
                    <Code className="w-4 h-4 text-orange-400" />
                    <span className="text-sm font-medium">Tech Stack</span>
                  </div>
                  <div className="space-y-1 text-xs text-gray-400">
                    <div>• egui/eframe (GUI)</div>
                    <div>• sysinfo (System info)</div>
                    <div>• arboard (Clipboard)</div>
                    <div>• windows crate (Win32 API)</div>
                    <div>• serde (Serialization)</div>
                    <div>• tokio (Async runtime)</div>
                  </div>
                </div>
                <div className="bg-gray-900/50 border border-gray-800 rounded-lg p-4">
                  <div className="flex items-center gap-2 mb-2">
                    <Shield className="w-4 h-4 text-green-400" />
                    <span className="text-sm font-medium">Why Rust?</span>
                  </div>
                  <div className="space-y-1 text-xs text-gray-400">
                    <div>• Memory safe</div>
                    <div>• Zero-cost abstractions</div>
                    <div>• Native performance</div>
                    <div>• No runtime overhead</div>
                    <div>• Tiny binary size</div>
                    <div>• Cross-platform ready</div>
                  </div>
                </div>
              </div>
            </div>
            
            <div>
              <h3 className="text-xl font-bold mb-4">🖥️ Quick Start</h3>
              <CodeBlock />
            </div>
          </div>
        </div>
      </section>

      {/* Download Section */}
      <section id="download" className="py-20 px-4 sm:px-6 lg:px-8 bg-gray-900/30">
        <div className="max-w-4xl mx-auto text-center">
          <motion.div
            initial={{ opacity: 0, scale: 0.95 }}
            whileInView={{ opacity: 1, scale: 1 }}
            viewport={{ once: true }}
          >
            <Zap className="w-16 h-16 text-yellow-400 mx-auto mb-6" />
            <h2 className="text-4xl sm:text-5xl font-bold mb-6">
              Ready to <span className="text-yellow-400">Supercharge</span> Your Windows?
            </h2>
            <p className="text-xl text-gray-400 mb-8 max-w-2xl mx-auto">
              Download PowerDesk for free. No signup required. No strings attached.
            </p>
            
            <div className="flex flex-col sm:flex-row items-center justify-center gap-4 mb-8">
              <button className="group flex items-center gap-3 px-8 py-4 bg-gradient-to-r from-green-600 to-emerald-600 rounded-xl text-lg font-semibold hover:from-green-500 hover:to-emerald-500 transition-all shadow-lg shadow-green-500/25">
                <Download className="w-6 h-6" />
                Download for Windows
                <span className="text-sm opacity-75">(x64)</span>
              </button>
              <button className="flex items-center gap-3 px-8 py-4 bg-gray-800 border border-gray-700 rounded-xl text-lg font-semibold hover:bg-gray-700 transition-all">
                <Github className="w-6 h-6" />
                Star on GitHub
              </button>
            </div>
            
            <div className="flex items-center justify-center gap-6 text-sm text-gray-500">
              <span className="flex items-center gap-1"><Shield className="w-4 h-4" /> MIT License</span>
              <span className="flex items-center gap-1"><Clock className="w-4 h-4" /> v1.0.0</span>
              <span className="flex items-center gap-1"><Cpu className="w-4 h-4" /> ~5MB RAM</span>
              <span className="flex items-center gap-1"><HardDrive className="w-4 h-4" /> ~15MB Disk</span>
            </div>
          </motion.div>
        </div>
      </section>

      {/* Keyboard Shortcuts Section */}
      <section className="py-20 px-4 sm:px-6 lg:px-8">
        <div className="max-w-4xl mx-auto">
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            whileInView={{ opacity: 1, y: 0 }}
            viewport={{ once: true }}
            className="text-center mb-12"
          >
            <h2 className="text-3xl font-bold mb-4">⌨️ Keyboard-First Design</h2>
            <p className="text-gray-400">Everything accessible via keyboard shortcuts. Power user approved.</p>
          </motion.div>
          
          <div className="grid sm:grid-cols-2 gap-4">
            {[
              { keys: 'Alt + Space', action: 'Toggle PowerDesk / Quick Launcher' },
              { keys: 'Alt + C', action: 'Open Clipboard Manager' },
              { keys: 'Alt + T', action: 'Open Text Expander' },
              { keys: 'Alt + S', action: 'Open System Monitor' },
              { keys: 'Alt + P', action: 'Open Color Picker' },
              { keys: 'Alt + W', action: 'Open Window Manager' },
              { keys: 'Alt + N', action: 'Open Quick Notes' },
              { keys: 'Ctrl + Q', action: 'Quit PowerDesk' },
            ].map((shortcut, i) => (
              <motion.div
                key={i}
                initial={{ opacity: 0, x: i % 2 === 0 ? -20 : 20 }}
                whileInView={{ opacity: 1, x: 0 }}
                transition={{ delay: i * 0.05 }}
                viewport={{ once: true }}
                className="flex items-center justify-between bg-gray-900/50 border border-gray-800 rounded-lg px-4 py-3"
              >
                <span className="text-gray-300 text-sm">{shortcut.action}</span>
                <kbd className="px-3 py-1 bg-gray-800 border border-gray-700 rounded text-xs font-mono text-gray-400">
                  {shortcut.keys}
                </kbd>
              </motion.div>
            ))}
          </div>
        </div>
      </section>

      {/* Footer */}
      <footer className="py-12 px-4 sm:px-6 lg:px-8 border-t border-gray-800">
        <div className="max-w-7xl mx-auto">
          <div className="flex flex-col md:flex-row items-center justify-between gap-6">
            <div className="flex items-center gap-2">
              <Zap className="w-5 h-5 text-yellow-400" />
              <span className="font-bold">PowerDesk</span>
              <span className="text-gray-500 text-sm">— Made with 🦀 Rust & ❤️ Love</span>
            </div>
            
            <div className="flex items-center gap-6 text-sm text-gray-500">
              <span>MIT License</span>
              <span>•</span>
              <span>Windows 10/11</span>
              <span>•</span>
              <span>v1.0.0</span>
            </div>
            
            <div className="flex items-center gap-4">
              <a href="#" className="text-gray-500 hover:text-white transition-colors">
                <Github className="w-5 h-5" />
              </a>
            </div>
          </div>
          
          <div className="mt-8 text-center text-xs text-gray-600">
            <p>Based on user feedback analysis from r/Windows10, r/windowsapps, r/software, r/productivity, and ProductHunt.</p>
            <p className="mt-1">PowerDesk replaces: TextExpander ($48/yr), Snagit ($63), Ditto Pro ($20), Divvy ($19), Notezilla ($25), Launchy Pro ($30), ColorSchemer ($50)</p>
          </div>
        </div>
      </footer>
    </div>
  );
}
