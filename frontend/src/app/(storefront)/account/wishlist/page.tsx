import { redirect } from "next/navigation";

/** The wishlist lives at /wishlist; the account sidebar links here and
 *  we keep a single implementation. */
export default function AccountWishlistPage() {
  redirect("/wishlist");
}
