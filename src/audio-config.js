/**
 * 音频性能配置文件
 * 
 * 如果播放仍然出现卡顿，可以调整以下参数：
 * - audioBufferSize: 音频缓冲区大小（帧数），越大越流畅但延迟越高
 *   推荐值: 512 (低延迟), 1024 (平衡), 2048 (流畅), 4096 (最流畅但高延迟)
 * 
 * - cacheSize: 媒体缓存大小（MB），越大可以缓存更多音频数据
 *   推荐值: 50-200 MB
 * 
 * - enableHardwareAcceleration: 是否启用硬件加速
 *   true: 启用（推荐），false: 禁用
 */

module.exports = {
    // 音频缓冲区大小（帧数）
    audioBufferSize: 2048,

    // 媒体缓存大小（MB）
    cacheSize: 100,

    // 硬件加速
    enableHardwareAcceleration: true,

    // 后台节流（false = 禁用，可防止后台音频中断）
    backgroundThrottling: false,

    // 阻止系统休眠
    preventSystemSleep: true,

    // 音频质量优先级
    // 'quality': 优先音质，可能增加延迟
    // 'latency': 优先低延迟，可能降低音质
    // 'balanced': 平衡模式（推荐）
    audioPriority: 'balanced'
};
