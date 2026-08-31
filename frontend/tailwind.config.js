/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{vue,js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {
      fontFamily: {
        serif: ['"Noto Serif SC"', 'Songti SC', 'STSong', 'Georgia', 'serif'],
        sans: ['"PingFang SC"', '"Hiragino Sans GB"', '"Microsoft YaHei"', 'system-ui', 'sans-serif'],
        mono: ['"JetBrains Mono"', '"Fira Code"', 'ui-monospace', 'monospace'],
      },
      colors: {
        paper: {
          50: '#fdfbf7',
          100: '#f9f5ec',
          200: '#f2ebd9',
          300: '#e8dcbe',
          400: '#d9c59d',
        },
        ink: {
          900: '#1e1915',
          800: '#2b241e',
          700: '#3e342c',
          600: '#584c40',
          500: '#756657',
          400: '#9e8e7c',
          300: '#c7bcae',
          200: '#e3dcce',
          100: '#f0ebe1',
        },
        wash: {
          sage: {
            bg: '#e2ede4',
            border: '#2e6040',
            text: '#17472c',
            hover: '#d3e4d6',
          },
          terracotta: {
            bg: '#fbeae3',
            border: '#9e371f',
            text: '#7e2712',
            hover: '#f6d8cd',
          },
          indigo: {
            bg: '#e4ecf7',
            border: '#224d80',
            text: '#153b69',
            hover: '#d1e1f3',
          },
          ochre: {
            bg: '#fdf3dc',
            border: '#9c751c',
            text: '#6d4f0b',
            hover: '#fae7bc',
          },
          lavender: {
            bg: '#f3ebf8',
            border: '#6f3b91',
            text: '#4d2169',
            hover: '#e7d6f0',
          },
        },
      },
    },
  },
  plugins: [],
}
