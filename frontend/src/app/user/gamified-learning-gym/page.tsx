'use client'

import { useState, useEffect } from 'react'
import { motion } from 'framer-motion'
import Link from 'next/link'
import { 
  ArrowLeft, 
  Award, 
  Target, 
  Zap, 
  Trophy, 
  Star,
  BookOpen,
  CheckCircle,
  XCircle,
  Clock
} from 'lucide-react'
import GlassCard from '@/components/GlassCard'
import GoldButton from '@/components/GoldButton'
import ProgressBar from '@/components/ProgressBar'
import { useAuth, useProfile, useNotifications } from '@/state/hooks'
import { formatXP, getXPForNextLevel, calculateLevel } from '@/utils/formatters'

interface LearningScenario {
  id: string
  title: string
  description: string
  claim_text: string
  correct_verdict: string
  difficulty_level: number
  category: string
  xp_reward: number
}

interface ScenarioResult {
  is_correct: boolean
  correct_verdict: string
  xp_earned: number
  level_up: boolean
  new_level: number
  new_milestones: string[]
  current_streak: number
}

export default function GamifiedLearningGymPage() {
  const { user } = useAuth()
  const { userProgress } = useProfile()
  const { showSuccess, showError } = useNotifications()
  
  const [scenarios, setScenarios] = useState<LearningScenario[]>([])
  const [currentScenario, setCurrentScenario] = useState<LearningScenario | null>(null)
  const [selectedVerdict, setSelectedVerdict] = useState('')
  const [showResult, setShowResult] = useState(false)
  const [scenarioResult, setScenarioResult] = useState<ScenarioResult | null>(null)
  const [isLoading, setIsLoading] = useState(true)
  const [categoryFilter, setCategoryFilter] = useState('all')
  const [difficultyFilter, setDifficultyFilter] = useState('all')

  const verdictOptions = [
    { value: 'True', label: 'True', color: 'text-green-600 bg-green-50 border-green-200' },
    { value: 'False', label: 'False', color: 'text-red-600 bg-red-50 border-red-200' },
    { value: 'PartiallyTrue', label: 'Partially True', color: 'text-yellow-600 bg-yellow-50 border-yellow-200' },
    { value: 'Misleading', label: 'Misleading', color: 'text-orange-600 bg-orange-50 border-orange-200' },
    { value: 'Unverifiable', label: 'Unverifiable', color: 'text-gray-600 bg-gray-50 border-gray-200' },
    { value: 'SatireParody', label: 'Satire/Parody', color: 'text-purple-600 bg-purple-50 border-purple-200' }
  ]

  useEffect(() => {
    if (user) {
      loadScenarios()
    }
  }, [user])

  const loadScenarios = async () => {
    try {
      setIsLoading(true)
      // Mock scenarios - in real app, this would call the gamified_learning canister
      const mockScenarios: LearningScenario[] = [
        {
          id: 'scenario_1',
          title: 'Climate Change Facts',
          description: 'Test your knowledge about climate change and global warming',
          claim_text: 'Global temperatures have increased by 1.1°C since pre-industrial times according to NASA data',
          correct_verdict: 'True',
          difficulty_level: 1,
          category: 'Environment',
          xp_reward: 100
        },
        {
          id: 'scenario_2',
          title: 'Vaccine Safety',
          description: 'Learn about vaccine safety and common misconceptions',
          claim_text: 'COVID-19 vaccines contain microchips for tracking people',
          correct_verdict: 'False',
          difficulty_level: 2,
          category: 'Health',
          xp_reward: 150
        },
        {
          id: 'scenario_3',
          title: 'Economic Statistics',
          description: 'Understanding economic data and unemployment calculations',
          claim_text: 'Unemployment rates only count people who are actively seeking work',
          correct_verdict: 'PartiallyTrue',
          difficulty_level: 3,
          category: 'Economics',
          xp_reward: 200
        },
        {
          id: 'scenario_4',
          title: 'Technology Claims',
          description: 'Fact-checking technology and AI-related claims',
          claim_text: 'Artificial intelligence will replace all human jobs by 2030',
          correct_verdict: 'Misleading',
          difficulty_level: 2,
          category: 'Technology',
          xp_reward: 150
        },
        {
          id: 'scenario_5',
          title: 'Historical Facts',
          description: 'Verify historical claims and events',
          claim_text: 'The Great Wall of China is visible from space with the naked eye',
          correct_verdict: 'False',
          difficulty_level: 1,
          category: 'Other',
          xp_reward: 100
        }
      ]
      
      setScenarios(mockScenarios)
    } catch (error) {
      console.error('Failed to load scenarios:', error)
      showError('Error', 'Failed to load learning scenarios')
    } finally {
      setIsLoading(false)
    }
  }

  const startScenario = (scenario: LearningScenario) => {
    setCurrentScenario(scenario)
    setSelectedVerdict('')
    setShowResult(false)
    setScenarioResult(null)
  }

  const submitVerdict = async () => {
    if (!currentScenario || !selectedVerdict) return

    try {
      // Mock scenario completion - in real app, this would call the canister
      const isCorrect = selectedVerdict === currentScenario.correct_verdict
      const xpEarned = isCorrect ? currentScenario.xp_reward : Math.floor(currentScenario.xp_reward / 2)
      
      const result: ScenarioResult = {
        is_correct: isCorrect,
        correct_verdict: currentScenario.correct_verdict,
        xp_earned: xpEarned,
        level_up: false,
        new_level: userProgress?.level || 1,
        new_milestones: [],
        current_streak: isCorrect ? (userProgress?.current_streak || 0) + 1 : 0
      }

      setScenarioResult(result)
      setShowResult(true)

      if (isCorrect) {
        showSuccess('Correct!', `You earned ${xpEarned} XP!`)
      } else {
        showError('Incorrect', 'Better luck next time! You still earned some XP.')
      }
    } catch (error) {
      console.error('Failed to submit verdict:', error)
      showError('Error', 'Failed to submit verdict')
    }
  }

  const nextScenario = () => {
    setCurrentScenario(null)
    setShowResult(false)
    setScenarioResult(null)
  }

  const filteredScenarios = scenarios.filter(scenario => {
    const categoryMatch = categoryFilter === 'all' || scenario.category === categoryFilter
    const difficultyMatch = difficultyFilter === 'all' || scenario.difficulty_level.toString() === difficultyFilter
    return categoryMatch && difficultyMatch
  })

  const categories = [...new Set(scenarios.map(s => s.category))]
  const nextLevelXP = getXPForNextLevel(userProgress?.total_xp || 0)
  const currentLevelProgress = userProgress ? 
    ((userProgress.total_xp % 1000) / 1000) * 100 : 0

  if (!user) {
    return (
      <div className="min-h-screen flex items-center justify-center">
        <div className="text-center">
          <h1 className="text-2xl font-bold text-gray-900 mb-4">Access Denied</h1>
          <p className="text-gray-600 mb-4">Please log in to access the Learning Gym.</p>
          <Link href="/login" className="btn-primary">
            Login
          </Link>
        </div>
      </div>
    )
  }

  // Scenario View
  if (currentScenario) {
    return (
      <div className="min-h-screen bg-gradient-to-br from-slate-50 to-blue-50 p-6">
        <div className="max-w-4xl mx-auto">
          <motion.div
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6 }}
          >
            <button
              onClick={() => setCurrentScenario(null)}
              className="inline-flex items-center text-primary-600 hover:text-primary-700 mb-6"
            >
              <ArrowLeft className="h-4 w-4 mr-2" />
              Back to Scenarios
            </button>

            <GlassCard className="p-8">
              {!showResult ? (
                <>
                  <div className="text-center mb-8">
                    <div className="flex items-center justify-center mb-4">
                      <div className={`w-12 h-12 rounded-full flex items-center justify-center ${
                        currentScenario.difficulty_level === 1 ? 'bg-green-100 text-green-600' :
                        currentScenario.difficulty_level === 2 ? 'bg-yellow-100 text-yellow-600' :
                        'bg-red-100 text-red-600'
                      }`}>
                        <Target className="h-6 w-6" />
                      </div>
                    </div>
                    <h1 className="text-2xl font-bold text-gray-900 mb-2">
                      {currentScenario.title}
                    </h1>
                    <p className="text-gray-600 mb-4">
                      {currentScenario.description}
                    </p>
                    <div className="flex items-center justify-center space-x-4 text-sm">
                      <span className="px-3 py-1 bg-blue-100 text-blue-800 rounded-full">
                        {currentScenario.category}
                      </span>
                      <span className="px-3 py-1 bg-purple-100 text-purple-800 rounded-full">
                        Level {currentScenario.difficulty_level}
                      </span>
                      <span className="px-3 py-1 bg-green-100 text-green-800 rounded-full">
                        {currentScenario.xp_reward} XP
                      </span>
                    </div>
                  </div>

                  <div className="mb-8 p-6 bg-gray-50 rounded-xl">
                    <h2 className="text-lg font-semibold text-gray-900 mb-4">
                      Claim to Verify:
                    </h2>
                    <p className="text-gray-800 text-lg leading-relaxed">
                      "{currentScenario.claim_text}"
                    </p>
                  </div>

                  <div className="mb-8">
                    <h3 className="text-lg font-semibold text-gray-900 mb-4">
                      What is your verdict?
                    </h3>
                    <div className="grid md:grid-cols-2 gap-3">
                      {verdictOptions.map((option) => (
                        <button
                          key={option.value}
                          onClick={() => setSelectedVerdict(option.value)}
                          className={`p-4 border-2 rounded-lg text-left transition-all ${
                            selectedVerdict === option.value
                              ? `${option.color} border-current`
                              : 'border-gray-200 hover:border-gray-300'
                          }`}
                        >
                          <div className="flex items-center">
                            <div className={`w-4 h-4 rounded-full border-2 mr-3 ${
                              selectedVerdict === option.value
                                ? 'border-current bg-current'
                                : 'border-gray-300'
                            }`}>
                              {selectedVerdict === option.value && (
                                <div className="w-full h-full rounded-full bg-white scale-50"></div>
                              )}
                            </div>
                            <span className="font-medium">{option.label}</span>
                          </div>
                        </button>
                      ))}
                    </div>
                  </div>

                  <div className="text-center">
                    <GoldButton
                      onClick={submitVerdict}
                      disabled={!selectedVerdict}
                      className="px-8 py-3"
                    >
                      Submit Verdict
                    </GoldButton>
                  </div>
                </>
              ) : (
                <div className="text-center">
                  <div className="mb-6">
                    {scenarioResult?.is_correct ? (
                      <CheckCircle className="h-16 w-16 text-green-500 mx-auto mb-4" />
                    ) : (
                      <XCircle className="h-16 w-16 text-red-500 mx-auto mb-4" />
                    )}
                    <h2 className={`text-2xl font-bold mb-2 ${
                      scenarioResult?.is_correct ? 'text-green-600' : 'text-red-600'
                    }`}>
                      {scenarioResult?.is_correct ? 'Correct!' : 'Incorrect'}
                    </h2>
                    <p className="text-gray-600 mb-4">
                      The correct answer was: <strong>{scenarioResult?.correct_verdict}</strong>
                    </p>
                  </div>

                  <div className="mb-6 p-4 bg-blue-50 rounded-lg">
                    <h3 className="font-semibold text-blue-900 mb-2">You earned:</h3>
                    <div className="text-2xl font-bold text-blue-600">
                      +{scenarioResult?.xp_earned} XP
                    </div>
                  </div>

                  {scenarioResult?.new_milestones && scenarioResult.new_milestones.length > 0 && (
                    <div className="mb-6 p-4 bg-yellow-50 rounded-lg">
                      <h3 className="font-semibold text-yellow-900 mb-2">New Milestones!</h3>
                      <div className="space-y-1">
                        {scenarioResult.new_milestones.map((milestone, index) => (
                          <div key={index} className="text-yellow-800">
                            🏆 {milestone}
                          </div>
                        ))}
                      </div>
                    </div>
                  )}

                  <div className="flex justify-center space-x-4">
                    <button
                      onClick={nextScenario}
                      className="btn-secondary"
                    >
                      Try Another Scenario
                    </button>
                    <Link href="/user/dashboard">
                      <button className="bg-white border border-gray-300 text-gray-700 hover:bg-gray-50 font-semibold py-2 px-4 rounded-lg transition-colors">
                        Back to Dashboard
                      </button>
                    </Link>
                  </div>
                </div>
              )}
            </GlassCard>
          </motion.div>
        </div>
      </div>
    )
  }

  // Main Learning Gym View
  return (
    <div className="min-h-screen bg-gradient-to-br from-slate-50 to-blue-50 p-6">
      <div className="max-w-7xl mx-auto">
        {/* Header */}
        <motion.div
          className="mb-8"
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6 }}
        >
          <Link 
            href="/user/dashboard"
            className="inline-flex items-center text-primary-600 hover:text-primary-700 mb-4"
          >
            <ArrowLeft className="h-4 w-4 mr-2" />
            Back to Dashboard
          </Link>
          
          <div className="flex items-center justify-between">
            <div>
              <h1 className="text-4xl font-bold text-gray-900 mb-2">
                Learning Gym
              </h1>
              <p className="text-gray-600">
                Practice your fact-checking skills and earn XP
              </p>
            </div>
            <div className="text-right">
              <div className="text-2xl font-bold text-primary-600">
                Level {userProgress?.level || 1}
              </div>
              <div className="text-sm text-gray-600">
                {formatXP(userProgress?.total_xp || 0)}
              </div>
            </div>
          </div>
        </motion.div>

        <div className="grid lg:grid-cols-3 gap-8">
          {/* Main Content */}
          <div className="lg:col-span-2 space-y-8">
            {/* Filters */}
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.6, delay: 0.1 }}
            >
              <GlassCard className="p-6">
                <div className="flex flex-col sm:flex-row gap-4">
                  <div className="flex-1">
                    <label className="block text-sm font-medium text-gray-700 mb-2">
                      Category
                    </label>
                    <select
                      value={categoryFilter}
                      onChange={(e) => setCategoryFilter(e.target.value)}
                      className="input-field"
                    >
                      <option value="all">All Categories</option>
                      {categories.map(category => (
                        <option key={category} value={category}>{category}</option>
                      ))}
                    </select>
                  </div>
                  
                  <div className="flex-1">
                    <label className="block text-sm font-medium text-gray-700 mb-2">
                      Difficulty
                    </label>
                    <select
                      value={difficultyFilter}
                      onChange={(e) => setDifficultyFilter(e.target.value)}
                      className="input-field"
                    >
                      <option value="all">All Levels</option>
                      <option value="1">Level 1 (Easy)</option>
                      <option value="2">Level 2 (Medium)</option>
                      <option value="3">Level 3 (Hard)</option>
                    </select>
                  </div>
                </div>
              </GlassCard>
            </motion.div>

            {/* Scenarios */}
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.6, delay: 0.2 }}
            >
              <GlassCard className="p-6">
                <h2 className="text-xl font-semibold text-gray-900 mb-6">
                  Available Scenarios ({filteredScenarios.length})
                </h2>

                {isLoading ? (
                  <div className="space-y-4">
                    {[...Array(3)].map((_, i) => (
                      <div key={i} className="animate-pulse">
                        <div className="h-32 bg-gray-200 rounded-lg"></div>
                      </div>
                    ))}
                  </div>
                ) : filteredScenarios.length > 0 ? (
                  <div className="grid gap-6">
                    {filteredScenarios.map((scenario) => (
                      <motion.div
                        key={scenario.id}
                        className="border border-gray-200 rounded-xl p-6 hover:border-primary-300 transition-colors cursor-pointer"
                        onClick={() => startScenario(scenario)}
                        whileHover={{ scale: 1.02 }}
                        transition={{ duration: 0.2 }}
                      >
                        <div className="flex items-start justify-between mb-4">
                          <div className="flex-1">
                            <div className="flex items-center gap-3 mb-2">
                              <span className="px-3 py-1 bg-blue-100 text-blue-800 rounded-full text-sm font-medium">
                                {scenario.category}
                              </span>
                              <span className={`px-3 py-1 rounded-full text-sm font-medium ${
                                scenario.difficulty_level === 1 ? 'bg-green-100 text-green-800' :
                                scenario.difficulty_level === 2 ? 'bg-yellow-100 text-yellow-800' :
                                'bg-red-100 text-red-800'
                              }`}>
                                Level {scenario.difficulty_level}
                              </span>
                              <span className="px-3 py-1 bg-purple-100 text-purple-800 rounded-full text-sm font-medium">
                                {scenario.xp_reward} XP
                              </span>
                            </div>
                            
                            <h3 className="text-lg font-semibold text-gray-900 mb-2">
                              {scenario.title}
                            </h3>
                            
                            <p className="text-gray-600 mb-3">
                              {scenario.description}
                            </p>
                            
                            <p className="text-sm text-gray-700 italic">
                              "{scenario.claim_text.substring(0, 100)}..."
                            </p>
                          </div>
                          
                          <div className="ml-4 flex-shrink-0">
                            <BookOpen className="h-6 w-6 text-primary-500" />
                          </div>
                        </div>

                        <div className="flex items-center justify-between pt-4 border-t border-gray-200">
                          <div className="flex items-center space-x-2 text-sm text-gray-600">
                            <Clock className="h-4 w-4" />
                            <span>~5 minutes</span>
                          </div>
                          
                          <button
                            className="text-primary-600 hover:text-primary-700 text-sm font-medium"
                            onClick={(e) => {
                              e.stopPropagation()
                              startScenario(scenario)
                            }}
                          >
                            Start Scenario →
                          </button>
                        </div>
                      </motion.div>
                    ))}
                  </div>
                ) : (
                  <div className="text-center py-12">
                    <BookOpen className="h-16 w-16 text-gray-400 mx-auto mb-4" />
                    <h3 className="text-xl font-medium text-gray-900 mb-2">
                      No scenarios found
                    </h3>
                    <p className="text-gray-600">
                      Try adjusting your filters to see more scenarios.
                    </p>
                  </div>
                )}
              </GlassCard>
            </motion.div>
          </div>

          {/* Sidebar */}
          <div className="space-y-8">
            {/* Progress */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.3 }}
            >
              <GlassCard className="p-6">
                <div className="flex items-center mb-4">
                  <Award className="h-5 w-5 text-primary-600 mr-2" />
                  <h3 className="text-lg font-semibold text-gray-900">Your Progress</h3>
                </div>
                
                <div className="space-y-4">
                  <div>
                    <div className="flex justify-between items-center mb-2">
                      <span className="text-sm font-medium text-gray-700">Level {userProgress?.level || 1}</span>
                      <span className="text-sm text-gray-600">{formatXP(userProgress?.total_xp || 0)}</span>
                    </div>
                    <ProgressBar
                      current={currentLevelProgress}
                      max={100}
                      showPercentage={false}
                      size="sm"
                    />
                    <div className="text-xs text-gray-500 mt-1">
                      {nextLevelXP > 0 ? `${nextLevelXP} XP to next level` : 'Max level reached!'}
                    </div>
                  </div>
                  
                  <div className="grid grid-cols-2 gap-4 text-center">
                    <div>
                      <div className="text-2xl font-bold text-secondary-600">
                        {userProgress?.completed_scenarios.length || 0}
                      </div>
                      <div className="text-xs text-gray-600">Completed</div>
                    </div>
                    <div>
                      <div className="text-2xl font-bold text-green-600">
                        {userProgress?.current_streak || 0}
                      </div>
                      <div className="text-xs text-gray-600">Streak</div>
                    </div>
                  </div>
                </div>
              </GlassCard>
            </motion.div>

            {/* Achievements */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.4 }}
            >
              <GlassCard className="p-6">
                <div className="flex items-center mb-4">
                  <Trophy className="h-5 w-5 text-primary-600 mr-2" />
                  <h3 className="text-lg font-semibold text-gray-900">Achievements</h3>
                </div>
                
                <div className="space-y-3">
                  {userProgress?.milestones_achieved && userProgress.milestones_achieved.length > 0 ? (
                    userProgress.milestones_achieved.map((milestone, index) => (
                      <div key={index} className="flex items-center p-2 bg-yellow-50 rounded-lg">
                        <Star className="h-4 w-4 text-yellow-500 mr-2" />
                        <span className="text-sm text-yellow-800">{milestone}</span>
                      </div>
                    ))
                  ) : (
                    <p className="text-gray-500 text-sm text-center py-4">
                      Complete scenarios to earn achievements!
                    </p>
                  )}
                </div>
              </GlassCard>
            </motion.div>

            {/* Leaderboard Preview */}
            <motion.div
              initial={{ opacity: 0, x: 20 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.6, delay: 0.5 }}
            >
              <GlassCard className="p-6">
                <div className="flex items-center mb-4">
                  <Zap className="h-5 w-5 text-primary-600 mr-2" />
                  <h3 className="text-lg font-semibold text-gray-900">Leaderboard</h3>
                </div>
                
                <div className="space-y-2 text-sm">
                  <div className="flex items-center justify-between p-2 bg-yellow-50 rounded">
                    <span>🥇 TopChecker</span>
                    <span className="font-medium">2,450 XP</span>
                  </div>
                  <div className="flex items-center justify-between p-2 bg-gray-50 rounded">
                    <span>🥈 FactMaster</span>
                    <span className="font-medium">2,100 XP</span>
                  </div>
                  <div className="flex items-center justify-between p-2 bg-orange-50 rounded">
                    <span>🥉 TruthSeeker</span>
                    <span className="font-medium">1,890 XP</span>
                  </div>
                  <div className="flex items-center justify-between p-2 rounded">
                    <span>4. You</span>
                    <span className="font-medium">{formatXP(userProgress?.total_xp || 0)}</span>
                  </div>
                </div>
              </GlassCard>
            </motion.div>
          </div>
        </div>
      </div>
    </div>
  )
}