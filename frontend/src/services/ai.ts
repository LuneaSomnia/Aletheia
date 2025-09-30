interface AIService {
  generateQuestionMirror: (claim: string) => Promise<string>
  summarizeEvidence: (evidence: string[]) => Promise<string>
  extractKeywords: (text: string) => Promise<string[]>
  checkMediaAuthenticity: (mediaUrl: string) => Promise<{
    authentic: boolean
    confidence: number
    analysis: string
  }>
  generateLearningScenario: (category: string, difficulty: number) => Promise<{
    title: string
    description: string
    claim: string
    correctVerdict: string
  }>
}

class AIClient implements AIService {
  private apiKey: string
  private apiUrl: string

  constructor() {
    this.apiKey = process.env.NEXT_PUBLIC_AI_API_KEY || ''
    this.apiUrl = process.env.NEXT_PUBLIC_AI_API_URL || 'https://api.openai.com/v1'
    
    if (!this.apiKey) {
      console.warn('AI API key not configured')
    }
  }

  private async makeRequest(endpoint: string, data: any) {
    if (!this.apiKey) {
      throw new Error('AI API key not configured')
    }

    const response = await fetch(`${this.apiUrl}${endpoint}`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        'Authorization': `Bearer ${this.apiKey}`
      },
      body: JSON.stringify(data)
    })

    if (!response.ok) {
      throw new Error(`AI API request failed: ${response.statusText}`)
    }

    return response.json()
  }

  async generateQuestionMirror(claim: string): Promise<string> {
    const response = await this.makeRequest('/chat/completions', {
      model: 'gpt-3.5-turbo',
      messages: [
        {
          role: 'system',
          content: 'You are an expert fact-checker. Generate a clear, focused question that captures the essence of the claim to be verified. The question should be specific and answerable through evidence.'
        },
        {
          role: 'user',
          content: `Generate a verification question for this claim: "${claim}"`
        }
      ],
      max_tokens: 100,
      temperature: 0.3
    })

    return response.choices[0].message.content.trim()
  }

  async summarizeEvidence(evidence: string[]): Promise<string> {
    const evidenceText = evidence.join('\n\n')
    
    const response = await this.makeRequest('/chat/completions', {
      model: 'gpt-3.5-turbo',
      messages: [
        {
          role: 'system',
          content: 'You are an expert fact-checker. Summarize the provided evidence in a clear, objective manner, highlighting key points that support or contradict the claim.'
        },
        {
          role: 'user',
          content: `Summarize this evidence: ${evidenceText}`
        }
      ],
      max_tokens: 300,
      temperature: 0.3
    })

    return response.choices[0].message.content.trim()
  }

  async extractKeywords(text: string): Promise<string[]> {
    const response = await this.makeRequest('/chat/completions', {
      model: 'gpt-3.5-turbo',
      messages: [
        {
          role: 'system',
          content: 'Extract 5-10 relevant keywords from the given text. Return only the keywords separated by commas.'
        },
        {
          role: 'user',
          content: text
        }
      ],
      max_tokens: 100,
      temperature: 0.3
    })

    const keywords = response.choices[0].message.content.trim()
    return keywords.split(',').map((k: string) => k.trim())
  }

  async checkMediaAuthenticity(mediaUrl: string): Promise<{
    authentic: boolean
    confidence: number
    analysis: string
  }> {
    // Note: This would require specialized AI models for media analysis
    // For now, return a placeholder response
    return {
      authentic: true,
      confidence: 0.75,
      analysis: 'Media authenticity check not yet implemented. This would require specialized AI models for image/video analysis.'
    }
  }

  async generateLearningScenario(category: string, difficulty: number): Promise<{
    title: string
    description: string
    claim: string
    correctVerdict: string
  }> {
    const response = await this.makeRequest('/chat/completions', {
      model: 'gpt-3.5-turbo',
      messages: [
        {
          role: 'system',
          content: `You are creating fact-checking training scenarios. Generate a realistic claim in the ${category} category with difficulty level ${difficulty}/10. Include a title, description, the claim text, and the correct verdict (True, False, PartiallyTrue, Misleading, Unverifiable, or SatireParody). Format as JSON.`
        },
        {
          role: 'user',
          content: `Create a fact-checking scenario for category: ${category}, difficulty: ${difficulty}`
        }
      ],
      max_tokens: 400,
      temperature: 0.7
    })

    try {
      return JSON.parse(response.choices[0].message.content.trim())
    } catch {
      // Fallback if JSON parsing fails
      return {
        title: `${category} Fact-Check Challenge`,
        description: 'Practice your fact-checking skills with this scenario.',
        claim: 'This is a sample claim for training purposes.',
        correctVerdict: 'Unverifiable'
      }
    }
  }
}

export const aiClient = new AIClient()
export type { AIService }