const fs = require('node:fs');
const { version } = require('../package.json');
fs.mkdirSync('release', { recursive: true });
fs.copyFileSync('src-tauri/target/release/xiaoxiao-pet.exe', 'release/笑笑桌宠 ' + version + '.exe');
