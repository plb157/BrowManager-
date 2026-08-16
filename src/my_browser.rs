// Управление браузером

use std::{
        error::Error, time::Duration, 
    };

use playhard::{
        launcher::LaunchOptions,
        Browser,
    };

use playhard_automation::{
        LoadState, 
        NavigateOptions, 
        Page
    } ;

use playhard_cdp::PageNavigateResult ;

use log::{  // импорт макросов логирования
        error,
        trace,
    } ;

/// Управляющая структура браузера
pub struct MyBrowser {
    options:    Option<LaunchOptions>,  // опции запуска браузера
    browser:    Option<Browser>,        // браузер
    pub tab:    Option<Page>,           // вкладка (в ней открываются страницы)
}

const INIT_PART: &str = "[INIT]" ;  // наименование раздела инициализации

const SHUTDOWN_PART: &str = "[SHUTDOWN]" ;

const TIMEOUT_PAGE_LOAD: u64 = 120 ;    // время ожидания загрузки  страницы (secs)

const LOAD_URL_PART: &str = "[LOAD_URL]" ;

// реализация методов для браузера
impl MyBrowser {

    /// инициация структуры браузера
    pub fn new() ->MyBrowser {
        trace!("{INIT_PART} Начальная инициализация MyBrowser") ;
        MyBrowser { 
            options: None, 
            browser: None, 
            tab: None 
        }
    }

    /// установка опций для старта браузера
    pub fn set_options(
            &mut self,
            options: &LaunchOptions
           )
    {
        self.options = Some(options.clone()) ;
    }

    /// Запуск браузера (инициализация self.browser)
    pub async fn launch_browser(&mut self) -> core::result::Result<(), Box<dyn Error>> {
        match &self.options {
            Some(l_opt) => {
                self.browser = match Browser::launch(l_opt.clone()).await {
                    Ok(br) => {
                        Some(br)
                    },
                    Err(err) => {
                        error!("{INIT_PART} Ошибка инициализации браузера: {err}") ;
                        return Err(" Ошибка инициализации браузера: {err}".into());
                    },
                } ;
            },
            None => {
                error!("{INIT_PART} Опции браузера не установлены") ;
                return Err("Опции браузера не установлены".into());
            }
        }

        Ok(())
    }

    // признак необходимости инициализации
    pub fn need_run(&self) ->bool {
        self.browser.is_none()
    }

    /// Закрытие браузера
    pub async fn shutdown_browser(&mut self) ->Result<(), Box<dyn Error>> {
        if let Some(brow) = self.browser.take() {   // берёт значение из Option, оставляя на его месте None
            if let Err(err) = brow.shutdown().await {
                let text_mess = format!("Ошибка закрытия браузера: {err}") ;
                error!("{SHUTDOWN_PART} {text_mess}") ;
                self.tab = None ;
                return Err(text_mess.into());
            }
        } else {
            let text_mess = "Браузер не инициализирован";
            error!("{SHUTDOWN_PART} {text_mess}") ;
            return Err(text_mess.into()) ;
        }

        Ok(())
    }

    /// открытие новой вкладки
    pub async fn new_tab(&mut self) -> core::result::Result<(), Box<dyn Error>> {

        match &self.browser {
            Some(br) => {
                if let Some(_) = &self.tab {
                    let text_mess = "Вкладка уже инициализирована" ;
                    error!("{INIT_PART} {text_mess}") ;
                    return Err(text_mess.into());
                }

                self.tab = match br.new_page().await {
                    Ok(pg) => {
                        Some(pg)
                    },
                    Err(err) => {
                        let text_mess = format!("Ошибка открытия новой вкладки: {err}") ;
                        error!("{INIT_PART} {text_mess}") ;
                        return Err(text_mess.into());
                    },
                } ;
            },
            None => {
                let text_mess = "Браузер не инициализирован" ;
                error!("{INIT_PART} {text_mess}") ;
                return Err(text_mess.into());
            }
        }

        Ok(())
    }

    /// признак необходимости открытия new tab
    pub fn need_new_tab(&self) ->bool {
        self.tab.is_none()
    }

    /// Загрузка url в Tab
    pub async fn load_url(&mut self, url: &str) ->Result<PageNavigateResult, Box<dyn Error>> {
        if url.trim().is_empty() {
            let text_mess = "url is empty" ;
            error!("{LOAD_URL_PART} {text_mess}") ;
            return Err(format!("{LOAD_URL_PART} {text_mess}").into());
        }

        match &self.tab {
            Some(tb) => {
                match 
                    tb.goto_with_options(
                        url, 
                        NavigateOptions{
                            wait_until: LoadState::DomContentLoaded, 
                            timeout: Duration::from_secs(TIMEOUT_PAGE_LOAD)
                        }).await
                {
                    Ok(page_nav) => Ok(page_nav),
                    Err(err) => {
                        let text_mess = format!("Ошибка загрузки страницы: {url}, error: {err}") ;
                        error!("{LOAD_URL_PART} {text_mess}") ;
                        return Err(text_mess.into());
                    },
                }
            },
            None => {
                let text_mess = format!("self.tab не инициализирован") ;
                error!("{LOAD_URL_PART} {text_mess}") ;
                return Err(text_mess.into());
            }
        }
    }

}