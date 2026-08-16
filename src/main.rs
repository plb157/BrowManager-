use std::{
        time::Duration
    };

mod my_browser; // модуль браузера

mod tor_bridge; // модуль получения TOR Bridge

use env_logger ;    // простой логер

use log::{
        error, 
    } ;

// timeout между запусками получения данных
const TIME_OUT_BETWEEN_RUN: u64 = 180 ;  // sec

// максимальное количество попыток взятия страницы
const MAX_TRY_GET_PAGES: u16 = 100 ;

// время между попытками получить bridges
const TIME_BETWEEN_PAGES: u64 = 5 ;     // secs


const NAME_PART: &str = "[MAIN]" ;  // название части

// Точка входа
#[tokio::main]
pub async fn main() -> ! {  // функция никогда не возвращает управление (never type) 

    env_logger::init(); // инициализация глобального логера

    let mut ind = 0u64 ;
    // вечный цикл
    loop {
        if ind > 0 {
            tokio::time::sleep(Duration::from_secs(TIME_OUT_BETWEEN_RUN)).await ;
        }

        // начальная инициация браузера
        let mut browser = my_browser::MyBrowser::new() ;

        // установка опцмй браузера
        browser.set_options(&tor_bridge::get_options());


        if browser.need_run() {    // необходимость инициализации
            if let Err(_) = browser.launch_browser().await {
                continue ;
            }
        }

        if browser.need_new_tab() { // необходимо открыть new Tab
            if let Err(_) = browser.new_tab().await {
                let _ = browser.shutdown_browser().await ;
                continue ;                
            }
        }

        // список всех Bridges
        let mut list_all_bridges: Vec<String> = vec![] ;

        let mut is_normal = false ;    // признак нормально полученияbridges

        // получение всех необъодимых видов bridges
        for type_br in [tor_bridge::TypeBridge::Obfs4, tor_bridge::TypeBridge::Webtunnel] {

            is_normal = false ;
            // Заогрузка всех Bridges указанного типа
            for i in 0..MAX_TRY_GET_PAGES {
                if i > 0 {
                    tokio::time::sleep(Duration::from_secs(TIME_BETWEEN_PAGES)).await ;
                }
                // получить bridges 
                match tor_bridge::get_britges(
                                &mut browser, 
                                &type_br
                            ).await {
                        Ok(v) => {  // данные получены
                            is_normal = true ;
                            list_all_bridges.extend(v);
                            break ;
                        },
                        Err(_) => { // ошибка получения данных
                            is_normal = false ;
                            continue;
                        }
                } ;
            }

            if ! is_normal {
                error!("{NAME_PART} Ошибка получения Bridges") ;
                break ;
            }

        }

        if ! is_normal {    // аварийное завершение сбора данных
            let _ = browser.shutdown_browser().await ;
            continue;
        }

        if list_all_bridges.len() == 0 {
            error!("Список Bridges пуст") ;
            let _ = browser.shutdown_browser().await ;
            continue;            
        }

        println!("all bridges: {list_all_bridges:#?}") ;

        let _ = browser.shutdown_browser().await ;

        ind = ind.wrapping_add(1) ;
    }

}