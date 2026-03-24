<template>
  <div class="home">
    <h1>链接分享</h1>

    <LinkForm v-if="authStore.isLoggedIn" @submit="handleSubmit" />

    <div v-if="linksStore.loading" class="loading">加载中...</div>
    <div v-else-if="linksStore.error" class="error">{{ linksStore.error }}</div>
    <div v-else class="links-list">
      <LinkCard
        v-for="link in linksStore.links"
        :key="link.id"
        :link="link"
        :can-delete="authStore.user?.id === link.user_id"
        @delete="handleDelete"
      />
      <p v-if="linksStore.links.length === 0" class="empty">暂无链接</p>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onMounted } from 'vue'
import { useAuthStore } from '@/stores/auth'
import { useLinksStore, type Link } from '@/stores/links'
import LinkCard from '@/components/LinkCard.vue'
import LinkForm from '@/components/LinkForm.vue'

const authStore = useAuthStore()
const linksStore = useLinksStore()

onMounted(() => {
  linksStore.fetchLinks()
})

async function handleSubmit(title: string, url: string) {
  try {
    await linksStore.addLink(title || null, url)
  } catch (e) {
    alert(e instanceof Error ? e.message : '添加失败')
  }
}

async function handleDelete(id: string) {
  if (!confirm('确定要删除这个链接吗？')) return
  try {
    await linksStore.removeLink(id)
  } catch (e) {
    alert(e instanceof Error ? e.message : '删除失败')
  }
}
</script>

<style scoped>
.home {
  max-width: 800px;
  margin: 0 auto;
  padding: 2rem;
}

h1 {
  margin-bottom: 1.5rem;
  text-align: center;
}

.loading,
.error,
.empty {
  text-align: center;
  padding: 2rem;
  color: #666;
}

.error {
  color: #dc3545;
}

.links-list {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}
</style>