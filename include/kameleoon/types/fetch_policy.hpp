#pragma once

#include <chrono>

namespace kameleoon
{
    /// Defines when remote visitor data is fetched from the Data API.
    class FetchPolicy
    {
    public:
        enum class Kind
        {
            Always,
            PerSession,
            MaxAge,
        };

        /// Fetches on every call.
        static FetchPolicy always() { return FetchPolicy(Kind::Always, {}); }
        /// Fetches once per visitor session.
        static FetchPolicy per_session() { return FetchPolicy(Kind::PerSession, {}); }
        /// Fetches only if the previous fetch is older than `max_age`.
        static FetchPolicy max_age(std::chrono::milliseconds max_age) { return FetchPolicy(Kind::MaxAge, max_age); }

        [[nodiscard]] Kind kind() const { return kind_; }
        /// Zero unless the kind is `Kind::MaxAge`.
        [[nodiscard]] std::chrono::milliseconds max_age_value() const { return max_age_; }

    private:
        // No public constructor: `{}` must not convert to a policy, otherwise it
        // is ambiguous with an empty `Completion` in `get_remote_visitor_data_async`.
        FetchPolicy(Kind kind, std::chrono::milliseconds max_age) : kind_(kind), max_age_(max_age) {}

        Kind kind_;
        std::chrono::milliseconds max_age_;
    };
} // namespace kameleoon
