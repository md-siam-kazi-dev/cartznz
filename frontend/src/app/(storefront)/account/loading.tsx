import { AccountOverviewSkeleton } from "@/components/skeletons/commerce-skeletons";

/**
 * Account loading state. Renders inside the account layout's content
 * section (the sidebar shell is already on screen), and covers all
 * /account subroutes that don't define their own loading state.
 */
export default function AccountLoading() {
  return <AccountOverviewSkeleton />;
}
