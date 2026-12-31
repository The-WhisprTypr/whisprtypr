import NextLink from "next/link";
import type { AnchorHTMLAttributes } from "react";

/** Pages of this site open without a reload. Everything else is an ordinary link. */
export function A({ href = "", ...rest }: AnchorHTMLAttributes<HTMLAnchorElement>) {
  const inside = href.startsWith("/") && !process.env.NEXT_PUBLIC_PLAIN_LINKS;
  return inside ? <NextLink href={href} {...rest} /> : <a href={href} {...rest} />;
}
