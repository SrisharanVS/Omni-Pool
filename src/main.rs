use axum::{
    extract::State,
    routing::{get, post},
    Router,
    Json,
};

mod orderbook;

use std::collections::BTreeMap;
use orderbook::OrderBook;
use orderbook::OrderEntry;
use orderbook::Order;
use std::sync::Arc;
use std::sync::Mutex;
use serde::{Serialize, Deserialize};
use ordered_float::OrderedFloat;

#[derive(Clone)]
pub struct BookState {
    pub orderbook: Arc<Mutex<OrderBook>>,
}


#[derive(Serialize)]
struct Response {
    status: String,
}

#[derive(Serialize)]
struct OrderBookResponse {
    yes_asks: Vec<(f64, Vec<OrderEntry>)>,
    yes_bids: Vec<(f64, Vec<OrderEntry>)>,
    no_asks: Vec<(f64, Vec<OrderEntry>)>,
    no_bids: Vec<(f64, Vec<OrderEntry>)>,
}

fn map_to_vec(
    map: &BTreeMap<OrderedFloat<f64>, Vec<OrderEntry>>
) -> Vec<(f64, Vec<OrderEntry>)> {
    map.iter()
        .map(|(k, v)| (k.into_inner(), v.clone()))
        .collect()
}

async fn place_bid(State(state): State<BookState>, Json(payload): Json<Order>) -> Json<Response> {
    let mut orderbook = state.orderbook.lock().unwrap();
    let transaction = orderbook.place_bid(payload);
    if transaction == 1 {
        return Json(Response {
            status: "Full Shares Sent".to_string(),
        });
    }
    else if transaction == 0 {
        return Json(Response {
            status: "Bid Placed in Orderbook".to_string(),
        });
    }
    else if transaction == 2 {
        return Json(Response {
            status: "Partial Shares Sent".to_string(),
        });
    }
    return Json(Response {
            status: "Unsuccessful Bid".to_string(),
    });
}

async fn place_ask(State(state): State<BookState>, Json(payload): Json<Order>) ->Json<Response> {
    let mut orderbook = state.orderbook.lock().unwrap();
    let transaction = orderbook.place_ask(payload);
    if transaction == 1 {
        return Json(Response {
            status: "Full Shares Sold".to_string(),
        });
    }
    else if transaction == 0 {
        return Json(Response {
            status: "Ask Placed in Orderbook".to_string(),
        });
    }
    else if transaction == 2 {
        return Json(Response {
            status: "Partial Shares Sold".to_string(),
        });
    }
    return Json(Response {
            status: "Unsuccessful Ask".to_string(),
    });
}

async fn get_orderbook(State(state): State<BookState>) -> Json<OrderBookResponse> {
    let orderbook = state.orderbook.lock().unwrap();
    // Here you would typically serialize the orderbook to JSON
    // For simplicity, we just return a placeholder response
    Json(OrderBookResponse {
        yes_asks: map_to_vec(&orderbook.yes_asks),
        yes_bids: map_to_vec(&orderbook.yes_bids),
        no_asks: map_to_vec(&orderbook.no_asks),
        no_bids: map_to_vec(&orderbook.no_bids),
    })

}

#[tokio::main]
async fn main() {
    let book_state = BookState {
        orderbook: Arc::new(Mutex::new(OrderBook::new())),
    };
    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/get-orderbook", get(get_orderbook))
        .route("/place-ask", post(place_ask))
        .route("/place-bid", post(place_bid))
        .with_state(book_state);

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
