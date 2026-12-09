use yew::prelude::*;

#[function_component(Login)]
pub fn login() -> Html {
    html! {
        <div class="login-container">
            <div class="login-card">
                <h1 class="login-title">{ "Cosmic Frontier" }</h1>
                <p class="login-subtitle">{ "Action Tracker" }</p>
                <p>{ "Sign in to continue" }</p>
                <a href="/auth/login" class="login-button">
                    { "Sign in with Google" }
                </a>
                // A plain link, not a router link: `/vendor` is a separate app
                // root chosen at page load, so it needs a full navigation.
                <p class="login-vendor-link">
                    { "Vendor? " }
                    <a href="/vendor">{ "View your open items" }</a>
                </p>
            </div>
        </div>
    }
}
