mod components;

use crate::components::clt::clt::Clt;
use crate::components::pj::pj::Pj;

use leptos::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;

use crate::components::utils::mask_currency;

#[component]
fn App() -> impl IntoView {
    let (salary, set_salary) = create_signal(String::new());
    let (deduct_clt, set_deduct_clt) = create_signal(String::new());
    let (deduct_pj, set_deduct_pj) = create_signal(String::new());
    let (vale, set_vale) = create_signal(String::new());
    let (plr, set_plr) = create_signal(String::new());

    let handle_input_salary = move |ev: web_sys::Event| {
        let input_element = ev.target().unwrap().dyn_into::<HtmlInputElement>().unwrap();
        let formatted_value = mask_currency(&input_element.value());
        input_element.set_value(&formatted_value);
        set_salary.set(formatted_value);
    };

    let handle_input_deductions_clt = move |ev: web_sys::Event| {
        let input_element = ev.target().unwrap().dyn_into::<HtmlInputElement>().unwrap();
        let formatted_value = mask_currency(&input_element.value());
        input_element.set_value(&formatted_value);
        set_deduct_clt.set(formatted_value);
    };

    let handle_input_deductions_pj = move |ev: web_sys::Event| {
        let input_element = ev.target().unwrap().dyn_into::<HtmlInputElement>().unwrap();
        let formatted_value = mask_currency(&input_element.value());
        input_element.set_value(&formatted_value);
        set_deduct_pj.set(formatted_value);
    };

    let handle_input_vale = move |ev: web_sys::Event| {
        let input_element = ev.target().unwrap().dyn_into::<HtmlInputElement>().unwrap();
        let formatted_value = mask_currency(&input_element.value());
        input_element.set_value(&formatted_value);
        set_vale.set(formatted_value);
    };

    let handle_input_plr = move |ev: web_sys::Event| {
        let input_element = ev.target().unwrap().dyn_into::<HtmlInputElement>().unwrap();
        let formatted_value = mask_currency(&input_element.value());
        input_element.set_value(&formatted_value);
        set_plr.set(formatted_value);
    };

    view! {
            <header class="header-advise">
              <p class="header-advise-text">
                  "Atenção: Os dados são meramente ilustrativos, não substituem a consultoria de um contador."
              </p>
            </header>
            <section>
            <div class="uk-container-expand">
                <div  class="uk-grid-small uk-grid-match" uk-grid>
                    <div class="uk-child-width-1-2@m uk-flex uk-flex-middle">
                        <div class="uk-card uk-card-body ">
                            <h1>"PJtizator"</h1>
                            <p>"Calculadora comparativa entre CLT e PJ no ramo de serviços de TI."</p>
                            <div class="uk-margin-small  uk-padding-small  uk-card uk-card-default uk-card-body ">
                                <h3 class="uk-card-title">"Inserção de dados gerais"</h3>
                                <div class="uk-margin">
                                    <label class="uk-form-label" for="form-stacked-text">"Remuneração"</label>
                                    <div class="uk-form-controls">
                                        <input
                                            class="uk-input uk-form-width-medium"
                                            type="text"
                                            placeholder="R$ 0,00"
                                            aria-label="Input"
                                            on:input=handle_input_salary
                                        />
                                    </div>
                                </div>
                                <div class="uk-margin">
                                    <label class="uk-form-label" for="form-stacked-text">"Soma dos Vales (ex: VA + VR)"</label>
                                    <div class="uk-form-controls">
                                        <input
                                            class="uk-input uk-form-width-medium"
                                            type="text"
                                            placeholder="R$ 0,00"
                                            aria-label="Input"
                                            on:input=handle_input_vale
                                        />
                                    </div>
                                </div>
                                <div class="uk-margin">
                                    <label class="uk-form-label" for="form-stacked-text">"PLR Anual"</label>
                                    <div class="uk-form-controls">
                                        <input
                                            class="uk-input uk-form-width-medium"
                                            type="text"
                                            placeholder="R$ 0,00"
                                            aria-label="Input"
                                            on:input=handle_input_plr
                                        />
                                    </div>
                                </div>
                        </div>
                      <div class="uk-margin-small uk-padding-small  uk-card uk-card-default uk-card-body">
                        <h3 class="uk-card-title">"Descontos CLT"</h3>
                            <div class="uk-margin">
                                <label class="uk-form-label" for="form-stacked-text">"Soma dos descontos diversos (ex: Plano de saude, VT)"</label>
                                <div class="uk-form-controls">
                                    <input
                                        class="uk-input uk-form-width-medium"
                                        type="text"
                                        placeholder="R$ 0,00"
                                        aria-label="Input"
                                        on:input=handle_input_deductions_clt
                                    />
                                </div>
                            </div>
                      </div>

                      <div class="uk-margin-small uk-padding-small uk-card uk-card-default uk-card-body">
                        <h3 class="uk-card-title">"Descontos PJ "</h3>
                            <div class="uk-margin">
                                <label class="uk-form-label" for="form-stacked-text">"Soma das despesas diversas (ex: Contador, Internet)"</label>
                                <div class="uk-form-controls">
                                    <input
                                        class="uk-input uk-form-width-medium"
                                        type="text"
                                        placeholder="R$ 0,00"
                                        aria-label="Input"
                                        on:input=handle_input_deductions_pj
                                    />
                                </div>
                            </div>
                      </div>

                </div>
              </div>
              <div class="uk-child-width-1-2@m">
                <div class="uk-container-expand">
                  <div class="uk-grid-small uk-grid-match" uk-grid>
                    <div class="uk-child-width-1-2@m">
                        <Clt salary=salary vale=vale deduct_clt=deduct_clt plr=plr/>
                    </div>
                    <div class="uk-child-width-1-2@m">
                        <Pj invoice=salary vale=vale deduct_pj=deduct_pj/>
                    </div>
                  </div>
                </div>
              </div>
           </div>
        </div>
        </section>
        <footer class="footer-advise">
            <p class="footer-advise-text">
                "2026 - Feito com ❤️ e Rust versão 1.5.1 "
            </p>
        </footer>

    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(|| view! { <App/>});
}
