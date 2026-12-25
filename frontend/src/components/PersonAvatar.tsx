import { useState } from "react";
import type { Person, PersonSummary } from "@/api/client";
import { getFullName, getInitials } from "@/lib/person";
import { cn } from "@/lib/utils";

type AvatarPerson = Pick<
  Person | PersonSummary,
  "first_name" | "last_name" | "avatar_url" | "is_self" | "is_living"
>;

interface PersonAvatarProps {
  person: AvatarPerson;
  size?: "sm" | "md" | "lg";
  className?: string;
}

const SIZE_CLASSES = {
  sm: "h-7 w-7 text-[11px]",
  md: "h-10 w-10 text-xs",
  lg: "h-12 w-12 text-sm",
} as const;

export function PersonAvatar({
  person,
  size = "md",
  className,
}: PersonAvatarProps) {
  const [imgFailed, setImgFailed] = useState(false);

  const showImg = Boolean(person.avatar_url) && !imgFailed;

  return (
    <div
      className={cn(
        "relative flex shrink-0 items-center justify-center overflow-hidden rounded-full font-semibold",
        SIZE_CLASSES[size],
        person.is_self
          ? "bg-primary text-primary-foreground ring-2 ring-primary/30"
          : !person.is_living
            ? "bg-muted text-muted-foreground"
            : "bg-accent text-accent-foreground",
        className,
      )}
    >
      {showImg ? (
        <img
          src={person.avatar_url!}
          alt={getFullName(person)}
          onError={() => setImgFailed(true)}
          className="h-full w-full object-cover"
        />
      ) : (
        <span>{getInitials(person)}</span>
      )}
    </div>
  );
}
