use leptos::children::{Children, ViewFnOnce};
use leptos::prelude::*;
use uf_product::components::{
    Caption1, Card, CardContent, CardFooter, CardHeader, CardHeaderAction, CardHeaderDescription,
    Subtitle1,
};

/// Card frame for every Welcome section: title, optional description and
/// header action, body, and optional footer.
#[component]
pub fn WelcomeCard(
    /// Card title.
    #[prop(into)]
    title: Signal<String>,
    /// One line under the title.
    #[prop(optional, into)]
    description: Option<Signal<String>>,
    /// Element id (help spotlight anchor).
    #[prop(optional)]
    id: Option<&'static str>,
    /// `data-testid` of the card wrapper.
    #[prop(optional)]
    test_id: Option<&'static str>,
    /// Right-aligned header control (Hide, Manage).
    #[prop(optional, into)]
    action: Option<ViewFnOnce>,
    /// Main card body content.
    children: Children,
    /// Optional footer content (links and buttons).
    #[prop(optional, into)]
    footer: Option<ViewFnOnce>,
) -> impl IntoView {
    let heading = move || view! { <Subtitle1>{move || title.get()}</Subtitle1> };
    // Orbital's header slots are optional props, so each combination is its own view.
    let header = match (description, action) {
        (Some(d), Some(a)) => view! {
            <CardHeader>
                {heading()}
                <CardHeaderDescription slot><Caption1>{move || d.get()}</Caption1></CardHeaderDescription>
                <CardHeaderAction slot>{a.run()}</CardHeaderAction>
            </CardHeader>
        }
        .into_any(),
        (Some(d), None) => view! {
            <CardHeader>
                {heading()}
                <CardHeaderDescription slot><Caption1>{move || d.get()}</Caption1></CardHeaderDescription>
            </CardHeader>
        }
        .into_any(),
        (None, Some(a)) => view! {
            <CardHeader>
                {heading()}
                <CardHeaderAction slot>{a.run()}</CardHeaderAction>
            </CardHeader>
        }
        .into_any(),
        (None, None) => view! { <CardHeader>{heading()}</CardHeader> }.into_any(),
    };
    view! {
        <div id=id data-testid=test_id>
            <Card>
                {header}
                <CardContent>
                    {children()}
                </CardContent>
                {footer.map(|footer| view! { <CardFooter>{footer.run()}</CardFooter> })}
            </Card>
        </div>
    }
}
