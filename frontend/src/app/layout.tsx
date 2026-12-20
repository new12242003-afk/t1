import type { Metadata, Viewport } from "next";
import { IBM_Plex_Sans_Thai } from "next/font/google";
import "./globals.css";

const plexThai = IBM_Plex_Sans_Thai({
  subsets: ["thai", "latin"],
  weight: ["400", "500", "600"],
  variable: "--font-plex-thai",
});

export const metadata: Metadata = {
  title: { default: "ระบบข้อมูลบุคลากร", template: "%s · ระบบข้อมูลบุคลากร" },
  description: "ระบบจัดการข้อมูลบุคลากรโรงพยาบาล (เว็บตัวอย่าง)",
  robots: { index: false, follow: false },
};

export const viewport: Viewport = { themeColor: "#ffffff" };

export default function RootLayout({ children }: LayoutProps<"/">) {
  return (
    <html lang="th" className={plexThai.variable}>
      <body className="bg-slate-50 font-sans text-slate-900 antialiased">{children}</body>
    </html>
  );
}
