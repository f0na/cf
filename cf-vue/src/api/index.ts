const API_BASE = import.meta.env.VITE_API_URL || 'http://127.0.0.1:8787'

interface ApiResponse<T> {
  data?: T
  error?: string
}

class ApiClient {
  private baseUrl: string

  constructor(baseUrl: string) {
    this.baseUrl = baseUrl
  }

  private getToken(): string | null {
    return localStorage.getItem('token')
  }

  private async request<T>(
    path: string,
    options: RequestInit = {}
  ): Promise<T> {
    const token = this.getToken()

    const headers: HeadersInit = {
      'Content-Type': 'application/json',
      ...options.headers,
    }

    if (token) {
      (headers as Record<string, string>)['Authorization'] = `Bearer ${token}`
    }

    const response = await fetch(`${this.baseUrl}${path}`, {
      ...options,
      headers,
    })

    const data = await response.json()

    if (!response.ok) {
      throw new Error(data.error || '请求失败')
    }

    return data
  }

  // Auth
  async register(username: string, password: string) {
    return this.request<{
      token: string
      user: { id: string; username: string; created_at: string }
    }>('/api/auth/register', {
      method: 'POST',
      body: JSON.stringify({ username, password }),
    })
  }

  async login(username: string, password: string) {
    return this.request<{
      token: string
      user: { id: string; username: string; created_at: string }
    }>('/api/auth/login', {
      method: 'POST',
      body: JSON.stringify({ username, password }),
    })
  }

  async getMe() {
    return this.request<{ id: string; username: string; created_at: string }>('/api/auth/me')
  }

  // Links
  async getLinks() {
    return this.request<
      Array<{
        id: string
        user_id: string
        title: string | null
        url: string
        created_at: string
        username: string | null
      }>
    >('/api/links')
  }

  async createLink(title: string | null, url: string) {
    return this.request<{ id: string; title: string | null; url: string; created_at: string }>(
      '/api/links',
      {
        method: 'POST',
        body: JSON.stringify({ title, url }),
      }
    )
  }

  async deleteLink(id: string) {
    return this.request<{ message: string }>(`/api/links/${id}`, {
      method: 'DELETE',
    })
  }
}

export const api = new ApiClient(API_BASE)