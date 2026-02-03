/** @type {import('tailwindcss').Config} */
module.exports = {
  content: ["./src/tailwind/**/*.{html,js}"],
  theme: {
    extend: {
      colors: {
        background: "#F3F3F3",
        sidebar: "#FFFFFF",
        activitybar: "#F0F0F0",
        menubar: "#FFFFFF",
        panel: "#FFFFFF",
        editor: "#F9F9F9",
        input: "#FFFFFF",
        hover: "#F3F3F3",
        hoverdark: "#E8E8E8",
        primary: "#0078D4",
        primaryhover: "#106EBE",
        success: "#107C10",
        warning: "#D83B01",
        error: "#A80000",
        info: "#0078D4",
        textprimary: "#1A1A1A",
        textsecondary: "#6A6A6A",
        borderprimary: "#E0E0E0",
        bordersecondary: "#D0D0D0",
        divider: "#F0F0F0",
      },
      boxShadow: {
        level1: "0 2px 4px rgba(0, 0, 0, 0.04)",
        level2: "0 4px 8px rgba(0, 0, 0, 0.08)",
        level3: "0 8px 16px rgba(0, 0, 0, 0.12)",
        focus: "0 0 0 2px rgba(0, 120, 212, 0.1)",
      },
      borderRadius: {
        sm: "4px",
        md: "8px",
      },
      fontFamily: {
        ui: ["Segoe UI", "Microsoft YaHei", "sans-serif"],
        code: ["Consolas", "Courier New", "monospace"],
      },
      fontSize: {
        base: "13px",
        small: "12px",
        title: "18px",
      },
    },
  },
  plugins: [],
};
