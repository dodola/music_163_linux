// Tauri adapter for settings-preload.js

const { invoke } = window.__TAURI__.core;

window.settingsAPI = {
  // 获取快捷键配置
  getShortcuts: () => invoke('get_shortcuts'),
  
  // 保存快捷键配置
  saveShortcuts: (shortcuts) => invoke('save_shortcuts', { shortcuts }),
  
  // 重置快捷键
  resetShortcuts: () => invoke('reset_shortcuts'),
  
  // 验证快捷键格式
  validateAccelerator: (accelerator) => invoke('validate_accelerator', { accelerator }),
  
  // 检查快捷键冲突
  checkConflict: (accelerator, excludeAction) => 
    invoke('check_accelerator_conflict', { accelerator, excludeAction })
};

console.log('Tauri Settings API loaded');
