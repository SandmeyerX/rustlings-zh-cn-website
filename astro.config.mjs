// @ts-check
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import starlightCodeblockFullscreen from 'starlight-codeblock-fullscreen'

// https://astro.build/config
export default defineConfig({
	integrations: [
		starlight({
			plugins: [
				starlightCodeblockFullscreen({
					// addToUntitledBlocks: true,
				}),
			],
			title: {
				'zh-CN': 'Rustlings 简体中文版',
				en: 'Rustlings in Simplified Chinese',
			},
			logo: {
				src: './src/assets/logo.png',
				replacesTitle: true,
			},
			social: [
				{ icon: 'github', label: 'GitHub', href: 'https://github.com/SandmeyerX/rustlings-zh-cn' }
			],
			sidebar: [
				{
					label: 'Guides',
					items: [
						{ autogenerate: {directory: 'guides' } }
					],
				},
				{
					label: 'Exercises',
					items: [
						{ autogenerate: { directory: 'exercises' } }
					]
				},
				{
					label: 'Reference',
					items: [{ autogenerate: { directory: 'reference' } }],
				},
			],
			defaultLocale: 'zh-cn',
			// 根 404 由 src/pages/404.astro 提供，禁用 Starlight 内置 /404 路由避免冲突
			disable404Route: true,
			locales: {
				"zh-cn": {
					label: '简体中文',
					lang: 'zh-CN',	
				},
				en: {
					label: 'English',
					lang: 'en',
				},
			},
		}),
	],
});
