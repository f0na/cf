import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { api } from '@/api'

export const useAuthStore = defineStore('auth', () => {
  const token = ref<string | null>(localStorage.getItem('token'))
  const user = ref<{ id: string; username: string; created_at: string } | null>(null)

  const isLoggedIn = computed(() => !!token.value)

  async function login(username: string, password: string) {
    const result = await api.login(username, password)
    token.value = result.token
    user.value = result.user
    localStorage.setItem('token', result.token)
    return result
  }

  async function register(username: string, password: string) {
    const result = await api.register(username, password)
    token.value = result.token
    user.value = result.user
    localStorage.setItem('token', result.token)
    return result
  }

  async function fetchUser() {
    if (!token.value) return null
    try {
      const result = await api.getMe()
      user.value = result
      return result
    } catch {
      logout()
      return null
    }
  }

  function logout() {
    token.value = null
    user.value = null
    localStorage.removeItem('token')
  }

  return {
    token,
    user,
    isLoggedIn,
    login,
    register,
    fetchUser,
    logout,
  }
})