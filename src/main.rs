use dioxus::prelude::*;

const MAIN_CSS: Asset = asset!("/assets/main.css");
const PHOTO: Asset = asset!("/assets/jeffry.jpg");
const FONTS: &str = "https://fonts.googleapis.com/css2?family=Plus+Jakarta+Sans:wght@500;700;800&family=Instrument+Serif:ital@1&display=swap";
const EFFECTS: &str = include_str!("../assets/effects.js");

const ARROW: &str = r##"<svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 12h14M13 6l6 6-6 6"/></svg>"##;
const FLIP: &str = r##"<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M20 11a8 8 0 0 0-14-4M4 4v4h4M4 13a8 8 0 0 0 14 4M20 20v-4h-4"/></svg>"##;
const CHECK: &str = r##"<svg width="30" height="30" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M8 12.5l3 3 5-6"/></svg>"##;

const STATS: [(&str, &str, &str); 3] = [
    ("6+", "Years in SAP", "yel"),
    ("11", "SAP modules", "mint"),
    ("4", "Industries", "lil"),
];

const FLOW: [(&str, &str, i32); 4] = [
    ("SAP HANA", "#e7efff", -2),
    ("n8n", "#ffe6df", 2),
    ("PostgreSQL", "#efe9ff", -2),
    ("Superset", "#dff7ee", 2),
];

const SKILLS: [(&str, &str, &str, &str, &[&str]); 4] = [
    ("ABAP core", "{ }", "yel", "Custom reports, forms, workflows, user exits, enhancements and interfaces across every major SAP module.",
        &["Reports", "Forms", "Workflows", "User Exits", "Enhancements", "Interfaces"]),
    ("UI & OData", "UI", "mint", "Web apps with BSP and SAP Fiori (SAPUI5), wired to the backend through OData services.",
        &["BSP", "Fiori", "SAPUI5", "OData (SEGW)"]),
    ("Data & BI", "BI", "lil", "Pipelines from SAP HANA to BW and SAC, plus an open-source BI stack.",
        &["SAP BW", "SAC", "Apache Superset", "PostgreSQL", "n8n", "Star / Snowflake"]),
    ("Integration", "API", "cor", "Connecting SAP to the outside world with REST APIs and custom interfaces.",
        &["REST API", "Salesforce", "Zebra Scanners", "e-Procurement", "e-Bidding", "POD", "SAP BTP"]),
];

const MODULES: [&str; 11] = ["SD", "MM", "FI", "CO", "PP", "PM", "FM", "WM", "PS", "QM", "HR"];

// (when, org, role, current, bullets)
const JOBS: [(&str, &str, &str, bool, &[&str]); 5] = [
    ("Jun 2022 – Present", "PT. Archi Indonesia, Tbk", "SAP ABAP Developer", true, &[
        "Built custom reports, user exits and programs across SD, MM, FI, CO, PP, PM, FM, PS and HR.",
        "Developed BSP and SAP Fiori (SAPUI5) apps connected through OData (SEGW).",
        "Orchestrated pipelines from SAP ERP HANA to SAP BW and SAP Analytics Cloud.",
        "Leading the BI move from SAC to Apache Superset with n8n ETL into PostgreSQL.",
    ]),
    ("Jun 2021 – Jun 2022", "PT. Central Mega Kencana", "SAP ABAP Developer", false, &[
        "Built reports, forms and user exits for MM, FI, CO and PP to cut data errors.",
        "Maintained SAP interfaces to external systems, including factory integration.",
        "Gave day-to-day technical support for MM, FI, CO and PP.",
    ]),
    ("Sep 2020 – Jun 2021", "ENESIS GROUP", "SAP Developer", false, &[
        "Developed custom components across SD, MM, FI, CO, QM, PP and WM.",
        "Built interfaces to e-Procurement, e-Bidding and Proof of Delivery systems.",
        "Worked with functional consultants on the SAP WMS rollout.",
        "Validated SAP BW/BPC data during critical financial closing periods.",
    ]),
    ("Jun 2019 – Sep 2020", "PT United Tractors Tbk", "SAP Developer", false, &[
        "Wrote ABAP programs, forms and user exits for SD, MM and WM.",
        "Connected SAP with Salesforce and Zebra Android scanners for real-time warehouse transactions.",
    ]),
    ("Oct 2017 – Jan 2018", "Smart Prima, Bandung", "Software Developer (Internship)", false, &[
        "Where it all started: my first professional software work.",
    ]),
];

const CERTS: [(&str, &str); 8] = [
    ("Advanced SAPUI5 Development", "SAP · Nov 2026"),
    ("UI Development with SAP Fiori", "SAP · Nov 2026"),
    ("SDG Innovation Accelerator for Young Professionals", "UN Global Compact Network Indonesia · Jul 2025"),
    ("Setting up an ABAP Environment on SAP BTP", "SAP · Mar 2024"),
    ("Learning the Basics of SAP Fiori", "SAP · Mar 2024"),
    ("SAP OData Services", "Udemy"),
    ("The Complete SAP Analytics Cloud Course", "Udemy"),
    ("SAP BW4HANA 2.0 SP07 Masterclass", "Udemy"),
];

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    // Runs once after the first render: scroll reveal, section tones, nav spy, card tilt.
    use_effect(|| {
        let _ = document::eval(EFFECTS);
    });

    rsx! {
        document::Title { "Jeffry Purwanto · SAP ABAP Developer" }
        document::Link { rel: "preconnect", href: "https://fonts.googleapis.com" }
        document::Stylesheet { href: FONTS }
        document::Stylesheet { href: MAIN_CSS }
        div { id: "bar" }
        div { class: "w",
            Nav {}
            Hero {}
            About {}
            Skills {}
            Experience {}
            Certs {}
            Contact {}
            footer { "© 2026 Jeffry Purwanto · Jakarta" }
        }
    }
}

#[component]
fn Nav() -> Element {
    rsx! {
        nav { class: "top",
            a { class: "logo h", href: "#", b { "J" } "Jeffry Purwanto" }
            div { class: "links",
                for (href, label) in [("#about", "About"), ("#skills", "Skills"), ("#experience", "Experience"), ("#certs", "Certifications")] {
                    a { key: "{href}", href: "{href}", "{label}" }
                }
            }
        }
    }
}

#[component]
fn Hero() -> Element {
    rsx! {
        header { class: "hero",
            div {
                h1 { class: "h st", style: "--i:0", "SAP that feels " em { "easy" } " to use." }
                p { class: "lead st", style: "--i:1",
                    "I’m Jeffry, an SAP ABAP developer with 6+ years of custom development, system integration and data modernization across mining, manufacturing, retail and logistics."
                }
                div { class: "cta st", style: "--i:2",
                    a { class: "btn b1", href: "#experience", "View my experience" }
                    a { class: "btn b2", href: "#contact", "Get in touch" }
                }
                div { class: "stats st", style: "--i:3",
                    {STATS.iter().enumerate().map(|(i, &(num, label, bg))| {
                        let style = format!("background:var(--{bg})");
                        rsx! {
                            div { key: "{i}", class: "stat", style: "{style}",
                                b { class: "h", "{num}" }
                                span { "{label}" }
                            }
                        }
                    })}
                }
            }
            IdCard {}
        }
    }
}

#[component]
fn IdCard() -> Element {
    let mut flipped = use_signal(|| false);
    rsx! {
        div { class: "lan", id: "lan",
            div { class: "swing",
                i { class: "strap" }
                div {
                    id: "c3",
                    class: if flipped() { "c3 flipped" } else { "c3" },
                    role: "button",
                    tabindex: "0",
                    "aria-label": "ID card. Press to flip.",
                    "aria-pressed": "{flipped}",
                    onclick: move |_| flipped.set(!flipped()),
                    onkeydown: move |e| match e.key() {
                        Key::Enter => {
                            e.prevent_default();
                            flipped.set(!flipped());
                        }
                        Key::Character(c) if c == " " => {
                            e.prevent_default();
                            flipped.set(!flipped());
                        }
                        _ => {}
                    },
                    div { class: "face front",
                        div { class: "tp",
                            span { "SAP DEV" }
                            i { class: "slot" }
                            span { class: "fb", "aria-hidden": "true", dangerous_inner_html: FLIP }
                        }
                        div { class: "ph",
                            img { alt: "Jeffry waving hello", width: "720", height: "900", src: PHOTO }
                        }
                        div { class: "meta",
                            b { class: "h", "Jeffry Purwanto" }
                            span { "SAP ABAP Developer" }
                            div { class: "tg",
                                em { style: "background:var(--yel)", "ABAP" }
                                em { style: "background:var(--mint)", "Fiori" }
                                em { style: "background:var(--lil)", "BW" }
                                em { style: "background:var(--cor)", "SAC" }
                                em { style: "background:var(--sky)", "Superset" }
                            }
                        }
                        span { class: "gl" }
                    }
                    div { class: "face back",
                        div { class: "wd",
                            i {}
                            i {}
                            i {}
                            small { "hello.abap" }
                        }
                        pre {
                            span { class: "c", "\" my first program of the day" }
                            {"\n"}
                            span { class: "k", "REPORT" }
                            " zhello.\n\n"
                            span { class: "k", "DATA" }
                            "(name)  = "
                            span { class: "s", "'Jeffry Purwanto'" }
                            ".\n"
                            span { class: "k", "DATA" }
                            "(years) = "
                            span { class: "n", "6" }
                            ".\n\n"
                            span { class: "k", "WRITE" }
                            ": / "
                            span { class: "s", {"|Hi, I'm { name }!|"} }
                            ".\n"
                            span { class: "k", "WRITE" }
                            ": / "
                            span { class: "s", {"|{ years }+ years of SAP.|"} }
                            ".\n\n"
                            span { class: "c", "\" let's build something together." }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn About() -> Element {
    rsx! {
        section { id: "about", class: "two rv",
            div {
                div { class: "eb", "About" }
                h2 { class: "h", span { class: "mk", span { "From the system to the screen." } } }
                p { class: "sub", style: "max-width:50ch",
                    "I work from the system all the way to the screen: custom ABAP programs, Fiori interfaces, integrations with outside systems, and the data pipelines that feed dashboards."
                }
                div { class: "chips", style: "margin-top:0",
                    for (label, bg) in [("Mining", "yel"), ("Manufacturing", "mint"), ("Retail", "cor"), ("Logistics", "lil")] {
                        span { key: "{label}", class: "pill", style: "background:var(--{bg});color:#161b3a;border:0", "{label}" }
                    }
                }
            }
            div { class: "card now st",
                span { class: "pill", "Now building" }
                h3 { class: "h", style: "margin:16px 0 8px", "A faster, cheaper BI stack" }
                p {
                    "Leading the move from SAP Analytics Cloud to Apache Superset, with automated n8n workflows feeding PostgreSQL to cut licensing costs and speed up dashboards."
                }
                div { class: "flow",
                    {FLOW.iter().enumerate().map(|(i, &(name, bg, rot))| {
                        let style = format!("background:{bg};transform:rotate({rot}deg)");
                        rsx! {
                            Fragment { key: "{i}",
                                if i > 0 { span { dangerous_inner_html: ARROW } }
                                span { class: "pill", style: "{style}", "{name}" }
                            }
                        }
                    })}
                }
            }
        }
    }
}

#[component]
fn Skills() -> Element {
    rsx! {
        section { id: "skills", class: "rv",
            div { class: "eb", "Skills" }
            h2 { class: "h", span { class: "mk", span { "Skills & tools" } } }
            p { class: "sub", "ABAP at the core, with Fiori, OData and a modern BI stack around it." }
            div { class: "bento",
                {SKILLS.iter().enumerate().map(|(i, &(title, icon, bg, desc, tags))| {
                    let style = format!("background:var(--{bg});--i:{i}");
                    rsx! {
                        div { key: "{i}", class: "card t st", style: "{style}",
                            div { class: "ic", "{icon}" }
                            h3 { class: "h", "{title}" }
                            p { "{desc}" }
                            div { class: "chips",
                                for tag in tags.iter() {
                                    span { key: "{tag}", class: "pill", style: "font-size:14px", "{tag}" }
                                }
                            }
                        }
                    }
                })}
            }
            h3 { class: "h", style: "font-size:24px;margin:44px 0 0", "SAP modules" }
            div { class: "mods",
                {MODULES.iter().enumerate().map(|(i, m)| {
                    let style = format!("--i:{}", (i % 6) as f32 * 0.5);
                    rsx! { span { key: "{m}", class: "tile st", style: "{style}", "{m}" } }
                })}
            }
        }
    }
}

#[component]
fn Experience() -> Element {
    rsx! {
        section { id: "experience", class: "rv", style: "max-width:1000px;margin:0 auto",
            div { class: "eb", "Experience" }
            h2 { class: "h", span { class: "mk", span { "Where I’ve worked" } } }
            p { class: "sub", "Five roles, from software intern to leading the BI modernization." }
            div { class: "tl",
                {JOBS.iter().enumerate().map(|(i, &(when, org, role, current, points))| {
                    let dx = if i % 2 == 1 { "50px" } else { "-50px" };
                    let style = format!("--i:0;--dx:{dx};--dy:0px");
                    rsx! {
                        div { key: "{i}", class: "job st", style: "{style}",
                            div { class: "when", b { "{when}" } span { "{org}" } }
                            div { class: "rail", i {} }
                            div { class: "card",
                                h3 { class: "h",
                                    "{role}"
                                    if current {
                                        " "
                                        span { class: "pill", style: "background:var(--mint);color:#161b3a;font-size:12px;padding:2px 12px;vertical-align:middle", "Current" }
                                    }
                                }
                                ul {
                                    for (n, p) in points.iter().enumerate() {
                                        li { key: "{n}", "{p}" }
                                    }
                                }
                            }
                        }
                    }
                })}
            }
        }
    }
}

#[component]
fn Certs() -> Element {
    rsx! {
        section { id: "certs", class: "rv",
            div { class: "eb", "Education & certifications" }
            h2 { class: "h", span { class: "mk", span { "Always learning." } } }
            p { class: "sub", "Especially around Fiori, BTP and data." }
            div { class: "card edu st",
                h3 { class: "h", "Universitas Komputer Indonesia" }
                p { "Bachelor’s degree, Computer Software Engineering, 2014 – 2018" }
            }
            div { class: "certs",
                {CERTS.iter().enumerate().map(|(i, &(name, by))| {
                    let style = format!("--i:{}", i % 6);
                    rsx! {
                        div { key: "{i}", class: "cert st", style: "{style}",
                            span { style: "display:contents", dangerous_inner_html: CHECK }
                            div { b { "{name}" } small { "{by}" } }
                        }
                    }
                })}
            }
        }
    }
}

#[component]
fn Contact() -> Element {
    rsx! {
        section { id: "contact", class: "end rv", style: "padding-top:64px",
            span { class: "cf", style: "width:220px;height:220px;background:var(--blue);right:-60px;top:-70px;opacity:.55" }
            span { class: "cf", style: "width:80px;height:80px;background:var(--yel);right:170px;bottom:-26px;opacity:.8" }
            span { class: "cf", style: "width:36px;height:36px;background:#ff7a5c;right:70px;bottom:96px" }
            h2 { class: "h", span { class: "mk", span { "Got an SAP or data project? Let’s talk." } } }
            p { "Reach me by email, LinkedIn or WhatsApp." }
            div { class: "cta",
                a { class: "btn b1", href: "mailto:jeffrypurwanto0304@gmail.com", "Email" }
                a { class: "btn b2", href: "https://www.linkedin.com/in/jeffry-purwanto", target: "_blank", rel: "noopener", "LinkedIn" }
                a { class: "btn b2", href: "https://wa.me/6281703494000", target: "_blank", rel: "noopener", "WhatsApp" }
            }
        }
    }
}
