<template>
  <form class="link-form" @submit.prevent="handleSubmit">
    <div class="form-row">
      <input
        v-model="title"
        type="text"
        placeholder="标题（可选）"
        class="title-input"
      />
      <input
        v-model="url"
        type="url"
        required
        placeholder="链接地址"
        class="url-input"
      />
      <button type="submit" :disabled="loading || !url">
        {{ loading ? '添加中...' : '添加' }}
      </button>
    </div>
    <p v-if="error" class="error">{{ error }}</p>
  </form>
</template>

<script setup lang="ts">
import { ref } from 'vue'

const emit = defineEmits<{
  submit: [title: string, url: string]
}>()

const title = ref('')
const url = ref('')
const loading = ref(false)
const error = ref('')

async function handleSubmit() {
  if (!url.value) return

  loading.value = true
  error.value = ''

  try {
    emit('submit', title.value, url.value)
    title.value = ''
    url.value = ''
  } catch (e) {
    error.value = e instanceof Error ? e.message : '添加失败'
  } finally {
    loading.value = false
  }
}
</script>

<style scoped>
.link-form {
  margin-bottom: 2rem;
}

.form-row {
  display: flex;
  gap: 0.5rem;
}

.title-input,
.url-input {
  padding: 0.75rem;
  border: 1px solid #ddd;
  border-radius: 4px;
  font-size: 1rem;
}

.url-input {
  flex: 1;
}

.title-input {
  width: 150px;
}

button {
  padding: 0.75rem 1.5rem;
  background: #42b883;
  color: white;
  border: none;
  border-radius: 4px;
  cursor: pointer;
}

button:disabled {
  opacity: 0.7;
  cursor: not-allowed;
}

.error {
  color: #dc3545;
  margin-top: 0.5rem;
}
</style>