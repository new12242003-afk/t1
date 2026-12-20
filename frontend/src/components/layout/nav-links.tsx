"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import { DashboardIcon, OrgIcon, PeopleIcon } from "@/components/ui/icons";

const links = [
  { href: "/dashboard", label: "แดชบอร์ด", Icon: DashboardIcon },
  { href: "/staff", label: "บุคลากร", Icon: PeopleIcon },
  { href: "/org", label: "หน่วยงาน", Icon: OrgIcon },
] as const;

export function NavList({ pathname }: { pathname: string }) {
  return (
    <ul className="flex gap-1 md:flex-col">
      {links.map(({ href, label, Icon }) => {
        const isCurrent = pathname === href || pathname.startsWith(`${href}/`);
        return (
          <li key={href}>
            <Link
              href={href}
              aria-current={isCurrent ? "page" : undefined}
              className="flex items-center gap-2 rounded-lg px-2.5 py-2 md:px-3 font-medium whitespace-nowrap text-slate-600 hover:bg-slate-100 hover:text-slate-900 aria-[current=page]:bg-blue-50 aria-[current=page]:text-blue-800"
            >
              <Icon />
              {label}
            </Link>
          </li>
        );
      })}
    </ul>
  );
}

export function NavLinks() {
  return <NavList pathname={usePathname()} />;
}
