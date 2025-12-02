use uuid::Uuid;
use std::collections::BTreeMap;
use std::cmp::min;
use ordered_float::OrderedFloat;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Debug, Clone)]
pub struct OrderEntry {
    pub id: String,
    pub user_id: String,
    pub quantity: u32,
    pub side: Side,
    pub price: f64,
    pub signature: String,
}

#[derive(Deserialize, Debug)]
pub struct Order {
    pub user_id: String,
    pub quantity: u32,
    pub boolean: String,
    pub side: String,
    pub price: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum Side {
    Bid,
    Ask,
}

// #[derive(Deserialize, Debug)]
// #[derive(PartialEq)]
// pub enum Boolean {
//     Yes,
//     No,
// }

pub struct OrderBook {
    pub id: String,
    pub yes_bids: BTreeMap<OrderedFloat<f64>, Vec<OrderEntry>>,
    pub yes_asks: BTreeMap<OrderedFloat<f64>, Vec<OrderEntry>>,
    pub no_bids: BTreeMap<OrderedFloat<f64>, Vec<OrderEntry>>,
    pub no_asks: BTreeMap<OrderedFloat<f64>, Vec<OrderEntry>>,
}

impl OrderBook {
    pub fn new() -> Self {
        let mut ob = Self {
            // id: Uuid::new_v4().to_string(),
            id: "orderbook_001".into(),
            yes_bids: BTreeMap::new(),
            yes_asks: BTreeMap::new(),
            no_bids: BTreeMap::new(),
            no_asks: BTreeMap::new(),
        };
        // let entry1: OrderEntry = OrderEntry {
        //     id: "order_001".into(),
        //     user_id: "user_123".into(),
        //     quantity: 1,
        //     side: Side::Bid,
        //     price: 0.6,
        //     signature: "abc123signature".into()
        // };
        // ob.yes_bids.entry(OrderedFloat(0.6)).or_default().push(entry1);
        // let entry2: OrderEntry = OrderEntry {
        //     id: "order_002".into(),
        //     user_id: "user_124".into(),
        //     quantity: 1,
        //     side: Side::Bid,
        //     price: 0.6,
        //     signature: "abc123signature".into()
        // };
        // ob.no_bids.entry(OrderedFloat(0.6)).or_default().push(entry2);
        ob
    }

    pub fn place_bid(&mut self, mut order: Order) -> u8 {
        if order.boolean == "Yes" {
            if let Some(mut existing_asks) = self.yes_asks.first_entry() {
                let existing_asks_entry = existing_asks.get_mut();
                loop {
                    let Some(e) = existing_asks_entry.first_mut() else { break; };
                    if e.quantity > order.quantity{
                        e.quantity -= order.quantity;
                        return 1;
                    } else if e.quantity == order.quantity {
                        existing_asks_entry.remove(0);
                        order.quantity = 0;
                        return 1;
                    } else {
                        order.quantity -= e.quantity;
                        existing_asks_entry.remove(0);
                    }
                }
            }
            if order.quantity > 0 {
                let negated_price: f64 = 1.00 - order.price;
                if let Some(entry) = self.no_bids.get_mut(&OrderedFloat(negated_price)) {
                    println!("{:?}", entry);
                    loop {
                        let Some(e) = entry.first_mut() else { break; };
                        if e.quantity > order.quantity{
                            e.quantity -= order.quantity;
                            return 1;
                        } else if e.quantity == order.quantity {
                            entry.remove(0);
                            order.quantity = 0;
                            return 1;
                        } else {
                            order.quantity -= e.quantity;
                            entry.remove(0);
                        }
                    }
                    if order.quantity > 0 {
                        self.yes_bids.entry(OrderedFloat(order.price)).or_default().push(OrderEntry {
                        id: Uuid::new_v4().to_string(),
                        user_id: order.user_id,
                        quantity: order.quantity,
                        side: Side::Bid,
                        price: order.price,
                        signature: "signature_placeholder".into(),
                        });
                        return 2;    
                    }
                } else { 
                    self.yes_bids.entry(OrderedFloat(order.price)).or_default().push(OrderEntry {
                        id: Uuid::new_v4().to_string(),
                        user_id: order.user_id,
                        quantity: order.quantity,
                        side: Side::Bid,
                        price: order.price,
                        signature: "signature_placeholder".into(),
                    });
                    return 0;
                };
            }
            //TODO: On-chain logic to transfer shares to bidder
        } else if order.boolean == "No" {
            if let Some(mut existing_asks) = self.no_asks.first_entry() {
                let existing_asks_entry = existing_asks.get_mut();
                loop {
                    let Some(e) = existing_asks_entry.first_mut() else { break; };
                    if e.quantity > order.quantity{
                        e.quantity -= order.quantity;
                        return 1;
                    } else if e.quantity == order.quantity {
                        existing_asks_entry.remove(0);
                        order.quantity = 0;
                        return 1;
                    } else {
                        order.quantity -= e.quantity;
                        existing_asks_entry.remove(0);
                    }
                }
            }
            if order.quantity > 0 {
                let negated_price: f64 = 1.00 - order.price;
                if let Some(entry) = self.yes_bids.get_mut(&OrderedFloat(negated_price)) {
                    //TODO: On-chain logic to transfer shares to bidder
                    println!("{:?}", entry);
                    loop {
                        let Some(e) = entry.first_mut() else { break; };
                        if e.quantity > order.quantity{
                            e.quantity -= order.quantity;
                            return 1;
                        } else if e.quantity == order.quantity {
                            entry.remove(0);
                            order.quantity = 0;
                            return 1;
                        } else {
                            order.quantity -= e.quantity;
                            entry.remove(0);
                        }
                    }
                    if order.quantity > 0 {
                        self.no_bids.entry(OrderedFloat(order.price)).or_default().push(OrderEntry {
                            id: Uuid::new_v4().to_string(),
                            user_id: order.user_id,
                            quantity: order.quantity,
                            side: Side::Bid,
                            price: order.price,
                            signature: "signature_placeholder".into(),
                        });
                        return 2;
                    }
                } else {
                    self.no_bids.entry(OrderedFloat(order.price)).or_default().push(OrderEntry {
                        id: Uuid::new_v4().to_string(),
                        user_id: order.user_id,
                        quantity: order.quantity,
                        side: Side::Bid,
                        price: order.price,
                        signature: "signature_placeholder".into(),
                    });
                    return 0;
                };
            }
        }
        return 0;
    }

    pub fn place_ask(&mut self, mut order: Order) -> u8 {
        if order.boolean == "Yes" {
            if let Some(mut entry) = self.yes_bids.last_entry() {
                println!("{:?}", entry);
                let entry = entry.get_mut();
                loop {
                    let Some(e) = entry.first_mut() else { break; };
                    if e.quantity > order.quantity{
                        e.quantity -= order.quantity;
                        return 1;
                    } else if e.quantity == order.quantity {
                        entry.remove(0);
                        order.quantity = 0;
                        return 1;
                    } else {
                        order.quantity -= e.quantity;
                        entry.remove(0);
                    }
                }
                if order.quantity > 0 {
                    self.yes_asks.entry(OrderedFloat(order.price)).or_default().push(OrderEntry {
                        id: Uuid::new_v4().to_string(),
                        user_id: order.user_id,
                        quantity: order.quantity,
                        side: Side::Ask,
                        price: order.price,
                        signature: "signature_placeholder".into(),
                    });
                    return 2;
                }
                // return 1;
            } else {
                self.yes_asks.entry(OrderedFloat(order.price)).or_default().push(OrderEntry {
                        id: Uuid::new_v4().to_string(),
                        user_id: order.user_id,
                        quantity: order.quantity,
                        side: Side::Ask,
                        price: order.price,
                        signature: "signature_placeholder".into(),
                    });
                return 0;
            }
        }
        else if order.boolean == "No" {
            if let Some(mut entry) = self.no_bids.last_entry() {
                println!("{:?}", entry);
                let entry = entry.get_mut();
                while order.quantity > 0 {
                    let Some(e) = entry.first_mut() else { break; };
                    if e.quantity > order.quantity{
                        e.quantity -= order.quantity;
                        return 1;
                    } else if e.quantity == order.quantity {
                        entry.remove(0);
                        order.quantity = 0;
                        return 1;
                    } else {
                        order.quantity -= e.quantity;
                        entry.remove(0);
                    }
                }
                if order.quantity > 0 {
                    self.no_asks.entry(OrderedFloat(order.price)).or_default().push(OrderEntry {
                        id: Uuid::new_v4().to_string(),
                        user_id: order.user_id,
                        quantity: order.quantity,
                        side: Side::Ask,
                        price: order.price,
                        signature: "signature_placeholder".into(),
                    });
                    return 2;
                }
                // return 1;
            } else {
                self.no_asks.entry(OrderedFloat(order.price)).or_default().push(OrderEntry {
                        id: Uuid::new_v4().to_string(),
                        user_id: order.user_id,
                        quantity: order.quantity,
                        side: Side::Ask,
                        price: order.price,
                        signature: "signature_placeholder".into(),
                    });
                return 0;
            }
        }
        return 0;
    }
}


// for e in entry.iter_mut() {
//     if order.quantity > 0 {
//         if e.quantity >= order.quantity{
//             e.quantity -= order.quantity;
//             //TODO: On-chain logic to transfer shares to asker
//         } else {
//             order.quantity -= e.quantity;
//             e.quantity = 0;
//             //TODO: On-chain logic to transfer shares to asker
//         }
//     } else {
//         break;
//     } 
// }