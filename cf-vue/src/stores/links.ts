import { defineStore } from 'pinia'
import { ref } from 'vue'
import { api } from '@/api'

export interface Link {
  id: string
  user_id: string
  title: string | null
  url: string
  created_at: string
  username: string | null
}

export const useLinksStore = defineStore('links', () => {
  const links = ref<Link[]>([])
  const loading = ref(false)
  const error = ref<string | null>(null)

  async function fetchLinks() {
    loading.value = true
    error.value = null
    try {
      links.value = await api.getLinks()
    } catch (e) {
      error.value = e instanceof Error ? e.message : '获取链接失败'
    } finally {
      loading.value = false
    }
  }

  async function addLink(title: string | null, url: string) {
    const result = await api.createLink(title, url)
    await fetchLinks()
    return result
  }

  async function removeLink(id: string) {
    await api.deleteLink(id)
    links.value = links.value.filter((l) => l.id !== id)
  }

  return {
    links,
    loading,
    error,
    fetchLinks,
    addLink,
    removeLink,
  }
})