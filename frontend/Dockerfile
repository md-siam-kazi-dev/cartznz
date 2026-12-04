# Cartznz frontend — multi-stage production image (Next.js standalone).
#
# NOTE (Phase 7): provided as deployment config; NOT built on the dev
# VM (no Docker there). First build happens on the target host — see
# docs/DEPLOYMENT.md.
#
# NEXT_PUBLIC_* variables are inlined at BUILD time by Next.js, so
# they are build args, not runtime env. Pass the real production
# values when building (compose.prod.yaml wires them from .env.prod).
#
# BACKEND_API_URL is deliberately NOT a build arg: the frontend uses a
# BFF pattern (Server Actions call the backend server-side), so the
# backend URL is a RUNTIME server env var, set on the runner container
# (compose.prod.yaml sets it to the internal compose-network address).
# It must never become a NEXT_PUBLIC_* var — that would expose it in
# the browser bundle, which is exactly what the BFF pattern avoids.
FROM node:24-alpine AS deps
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci

FROM node:24-alpine AS builder
WORKDIR /app
COPY --from=deps /app/node_modules ./node_modules
COPY . .
ARG NEXT_PUBLIC_APP_URL
ARG NEXT_PUBLIC_STRIPE_PUBLISHABLE_KEY
ENV NEXT_PUBLIC_APP_URL=$NEXT_PUBLIC_APP_URL \
    NEXT_PUBLIC_STRIPE_PUBLISHABLE_KEY=$NEXT_PUBLIC_STRIPE_PUBLISHABLE_KEY \
    NEXT_TELEMETRY_DISABLED=1
RUN npm run build

FROM node:24-alpine AS runner
WORKDIR /app
# BACKEND_API_URL is supplied at runtime (compose `environment:`), not
# baked into the image — see the builder-stage note above.
ENV NODE_ENV=production \
    NEXT_TELEMETRY_DISABLED=1 \
    PORT=3000 \
    HOSTNAME=0.0.0.0
# The standalone bundle includes its own minimal node_modules.
COPY --from=builder /app/public ./public
COPY --from=builder /app/.next/standalone ./
COPY --from=builder /app/.next/static ./.next/static
USER node
EXPOSE 3000
HEALTHCHECK --interval=30s --timeout=5s --start-period=20s --retries=3 \
    CMD wget -qO- http://127.0.0.1:3000/ >/dev/null 2>&1 || exit 1
CMD ["node", "server.js"]
