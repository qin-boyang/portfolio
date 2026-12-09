use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Title { "Developer Portfolio" }
        document::Meta {
            name: "description",
            content: "A developer portfolio built with Rust and Dioxus."
        }
        document::Stylesheet { href: asset!("/assets/main.css") }

        div { class: "page-wrap",
            header { class: "site-header",
                a { class: "wordmark", href: "#top", "aria-label": "Back to top",
                    span { class: "wordmark-mark", "✦" }
                    span { "BOYANG QIN" }
                }
                nav { class: "site-nav", "aria-label": "Main navigation",
                    a { href: "#rust", "Rust" }
                    a { href: "#kotlin", "Kotlin" }
                    a { href: "#java", "Java" }
                    a { href: "#about", "About" }
                    a { class: "nav-contact", href: "#contact", "Contact" }
                }
            }

            main { id: "top",
                section { class: "hero", "aria-label": "Introduction",
                    div { class: "terminal-window",
                        div { class: "terminal-bar",
                            div { class: "window-controls", "aria-hidden": "true",
                                span { class: "control control-close" }
                                span { class: "control control-minimize" }
                                span { class: "control control-expand" }
                            }
                            span { class: "terminal-title", "portfolio.rs" }
                            span { class: "terminal-mode", "RUST" }
                        }
                        div { class: "terminal-content",
                            p { class: "eyebrow", "SOFTWARE ENGINEER · PHOENIX, AZ" }
                            h1 { "Backend systems, " span { class: "accent-text", "built to scale." } }
                            p { class: "hero-copy",
                                "I build high-performance services and full-stack products with Rust, Kotlin, and Java—from exchange infrastructure to travel and financial platforms."
                            }
                            div { class: "hero-actions",
                                a { class: "button button-primary", href: "#rust", "Explore my work", span { "↓" } }
                                a { class: "button button-quiet", href: "#contact", "Say hello", span { "↗" } }
                            }
                            div { class: "code-sample",
                                div { class: "code-comment", "// Three languages. One focus: reliable software." }
                                div { class: "code-line", span { class: "code-purple", "async fn" } " " span { class: "code-yellow", "ship" } "(idea: " span { class: "code-green", "Product" } ") -> " span { class: "code-green", "Result" } " {" }
                                div { class: "code-line code-indent", span { class: "code-purple", "let" } " system = " span { class: "code-yellow", "design" } "(idea)." }
                                div { class: "code-line code-indent", "system.reliable().scalable().await" }
                                div { class: "code-line", "}}" }
                            }
                        }
                    }
                    div { class: "hero-note",
                        span { class: "note-dot" }
                        span { "RUST · KOTLIN · JAVA" }
                        span { class: "note-divider", "/" }
                        span { "BACKEND · FULL STACK · MOBILE" }
                    }
                }

                section { id: "rust", class: "content-section work-section language-section",
                    div { class: "section-heading",
                        p { class: "section-kicker", "01 / portfolio.rs" }
                        h2 { "Rust for " span { class: "muted-heading", "performance and control." } }
                        p { class: "section-intro",
                            "I build asynchronous services with Tokio and Axum, and use Dioxus to bring Rust into the frontend."
                        }
                    }
                    div { class: "project-grid",
                        article { class: "project-card project-featured",
                            div { class: "project-topline",
                                span { class: "project-index", "01" }
                                span { class: "project-label", "EXCHANGE PLATFORM" }
                            }
                            div { class: "project-icon project-icon-terminal", "aria-hidden": "true", "$_" }
                            h3 { "High-performance exchange backend" }
                            p { "Built concurrent exchange services with Rust, Tokio, and Axum. Integrated Binance APIs for BTC and ETH trading, with unmatched orders routed to external liquidity." }
                            div { class: "tag-list",
                                span { "Rust" }
                                span { "Tokio" }
                                span { "Axum" }
                                span { "Binance API" }
                            }
                        }
                        article { class: "project-card project-next",
                            div { class: "project-topline",
                                span { class: "project-index", "02" }
                                span { class: "project-label", "FULL STACK" }
                            }
                            div { class: "project-icon project-icon-plus", "aria-hidden": "true", "<>" }
                            h3 { "Rust frontend with Dioxus" }
                            p { "Extended Rust across the product with Dioxus frontends, alongside AWS deployment, CI/CD automation, and Cloudflare edge protection." }
                            div { class: "tag-list", span { "Dioxus" } span { "AWS" } span { "Cloudflare" } }
                        }
                    }

                    div { id: "migration-strategy", class: "migration-case-study",
                        div { class: "migration-case-header",
                            div {
                                p { class: "section-kicker", "ARCHITECTURE CASE STUDY · STRATEGY BLUEPRINT" }
                                h3 { "From Java monolith to Rust, one boundary at a time." }
                                p { class: "migration-lede", "A controlled path that separates domain design from technology change, keeps business behavior verifiable, and makes every migration reversible." }
                            }
                            div { class: "migration-result",
                                span { class: "migration-result-number", "≈60%" }
                                span { class: "migration-result-label", "less memory used" }
                                span { class: "migration-result-note", "Measured in completed Java-to-Rust service migrations" }
                            }
                        }

                        div { class: "migration-principle",
                            span { class: "migration-principle-label", "SEQUENCE MATTERS" }
                            p { "First establish domain boundaries. Then change the implementation. Evolve deployment only when the evidence calls for it." }
                        }

                        div { class: "migration-steps",
                            article { class: "migration-step",
                                div { class: "migration-step-top", span { class: "migration-step-number", "01" } span { class: "migration-step-phase", "PHASE ONE" } }
                                h4 { "Modularize Java first" }
                                p { "Map bounded contexts and make each module own its rules, domain model, and persistence operations. Replace cross-module repository access with explicit interfaces and events." }
                                div { class: "migration-checkpoint",
                                    strong { "Ready when" }
                                    span { "Dependencies are explicit, boundaries are tested, and existing APIs and behavior remain intact." }
                                }
                            }
                            article { class: "migration-step",
                                div { class: "migration-step-top", span { class: "migration-step-number", "02" } span { class: "migration-step-phase", "PHASE TWO" } }
                                h4 { "Extract a measured candidate" }
                                p { "Choose one well-bounded module using real latency, CPU, memory, and coupling data. Move it to Rust with Axum and Tokio behind the existing API contract; route traffic gradually through a gateway." }
                                div { class: "migration-checkpoint",
                                    strong { "Keep control" }
                                    span { "Define data ownership, run contract tests, compare side-effect-free shadow traffic, and retain a fast route back to Java." }
                                }
                            }
                            article { class: "migration-step",
                                div { class: "migration-step-top", span { class: "migration-step-number", "03" } span { class: "migration-step-phase", "PHASE THREE" } }
                                h4 { "Prove, then evolve" }
                                p { "Increase traffic only as reliability and resource metrics hold. Use idempotency, an outbox, or sagas where cross-service workflows need them; retire Java only after behavior and recovery are validated." }
                                div { class: "migration-checkpoint",
                                    strong { "Choose the right end state" }
                                    span { "Keep a Rust modular monolith unless independent scaling or ownership justifies microservices." }
                                }
                            }
                        }

                        div { class: "migration-guardrails",
                            span { class: "migration-guardrails-label", "GUARDRAILS" }
                            div { class: "tag-list",
                                span { "Stable API contracts" }
                                span { "Logical data ownership" }
                                span { "Incremental traffic shift" }
                                span { "Observable rollback" }
                                span { "No migration without a measured reason" }
                            }
                        }
                    }
                }

                section { id: "kotlin", class: "content-section language-section",
                    div { class: "section-heading",
                        p { class: "section-kicker", "02 / portfolio.kt" }
                        h2 { "Kotlin across " span { class: "muted-heading", "backend and mobile." } }
                        p { class: "section-intro", "From coroutine-driven APIs to shared iOS and Android apps, Kotlin helps me build responsive products across platforms." }
                    }
                    div { class: "project-grid kotlin-grid",
                        article { class: "project-card project-featured",
                            div { class: "project-topline", span { class: "project-index", "01" } span { class: "project-label", "TRAVEL · AMERICAN EXPRESS" } }
                            div { class: "project-icon", "aria-hidden": "true", "K" }
                            h3 { "Non-blocking hotel search gateway" }
                            p { "Architected a Kotlin and Spring Boot gateway aggregating hotel inventory and rates across supplier APIs. Kotlin Coroutines support high concurrency with lower thread overhead." }
                            div { class: "tag-list", span { "Kotlin" } span { "Spring Boot" } span { "Coroutines" } span { "API integration" } }
                        }
                        article { class: "project-card",
                            div { class: "project-topline", span { class: "project-index", "02" } span { class: "project-label", "CROSS-PLATFORM MOBILE" } }
                            div { class: "project-icon", "aria-hidden": "true", "↗" }
                            h3 { "Trading app with Kotlin Multiplatform" }
                            p { "Built a trading application with Compose Multiplatform, sharing approximately 95% of its code across iOS and Android." }
                            div { class: "tag-list", span { "KMP" } span { "Compose Multiplatform" } span { "iOS · Android" } }
                        }
                    }
                }

                section { id: "java", class: "content-section language-section",
                    div { class: "section-heading",
                        p { class: "section-kicker", "03 / portfolio.java" }
                        h2 { "Java for " span { class: "muted-heading", "enterprise-grade products." } }
                        p { class: "section-intro", "A decade of building full-stack applications and backend services for financial, tax, and mortgage platforms." }
                    }
                    div { class: "project-grid",
                        article { class: "project-card project-featured",
                            div { class: "project-topline", span { class: "project-index", "01" } span { class: "project-label", "FULL STACK · INTUIT" } }
                            div { class: "project-icon", "aria-hidden": "true", "J+" }
                            h3 { "Tax preparation platform" }
                            p { "Delivered core ProTax Online capabilities with React and Java Spring Boot, including immutable filing-state safeguards and an internal SDK for tax calculation services." }
                            div { class: "tag-list", span { "Java" } span { "Spring Boot" } span { "React" } span { "REST APIs" } }
                        }
                        article { class: "project-card",
                            div { class: "project-topline", span { class: "project-index", "02" } span { class: "project-label", "BACKEND · WELLS FARGO" } }
                            div { class: "project-icon", "aria-hidden": "true", "JVM" }
                            h3 { "Mortgage and document services" }
                            p { "Modernized a mortgage platform from Spring MVC to Spring Boot and built event-driven document generation for Loan Estimates and Closing Disclosures." }
                            div { class: "tag-list", span { "Java" } span { "Spring Boot" } span { "ActiveMQ" } span { "Oracle SQL" } }
                        }
                    }
                }

                section { id: "about", class: "content-section about-section",
                    div { class: "section-heading",
                        p { class: "section-kicker", "04 / EXPERIENCE" }
                        h2 { "Engineering systems " span { class: "muted-heading", "that matter." } }
                    }
                    div { class: "about-grid",
                        p { class: "about-copy",
                            "I’m a software engineer in Phoenix, currently building Kotlin services for American Express Travel. Previously, I developed tax products at Intuit and enterprise financial systems at Wells Fargo and TIAA. I also migrated performance-critical Java services to Rust, reducing memory use by about 60%."
                        }
                        div { class: "toolbox",
                            p { class: "toolbox-title", "CORE TOOLBOX" }
                            div { class: "tag-list toolbox-tags",
                                span { "Rust" }
                                span { "Axum · Tokio" }
                                span { "Kotlin · KMP" }
                                span { "Java · Spring" }
                                span { "AWS" }
                                span { "PostgreSQL" }
                                span { "Dioxus" }
                            }
                            p { class: "toolbox-note", "Dalian University of Technology · Mathematics" }
                        }
                    }
                }

                section { id: "contact", class: "contact-section",
                    div { class: "contact-terminal-mark", "aria-hidden": "true", "┌─" }
                    p { class: "section-kicker", "05 / CONTACT" }
                    h2 { "Let’s build something useful." }
                    p { class: "contact-copy", "Reach out to talk about backend engineering, full-stack products, or your next challenge." }
                    a { class: "button button-primary contact-button", href: "mailto:keaven07@hotmail.com",
                        "keaven07@hotmail.com" span { "↗" }
                    }
                }
            }

            footer { class: "site-footer",
                span { "© 2026 Boyang Qin · Built with Rust and Dioxus." }
                a { href: "#top", "Back to top ↑" }
            }
        }
    }
}
