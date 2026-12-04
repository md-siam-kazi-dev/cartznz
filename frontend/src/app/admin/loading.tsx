import { AdminListSkeleton } from "@/components/skeletons/admin-skeletons";

/**
 * Admin loading state. Renders inside the admin shell's content area
 * only (sidebar/header are already on screen) and covers all /admin
 * subroutes that don't define their own loading state.
 */
export default function AdminLoading() {
  return <AdminListSkeleton />;
}
