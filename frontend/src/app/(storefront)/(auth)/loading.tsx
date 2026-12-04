import { FormSkeleton } from "@/components/skeletons/admin-skeletons";

/**
 * Auth loading state. The (auth) layout centers content, so this is
 * just the form stack (heading + two fields + submit), matching the
 * login form's max-w-sm column. Register shows the same skeleton
 * briefly; its extra fields stream in without layout shift in the
 * column width.
 */
export default function AuthLoading() {
  return <FormSkeleton fields={2} heading className="max-w-sm" />;
}
