//! FCF semantics: `fcf_latest_yi` is a measured `OCF − capex` whenever both
//! components exist. The fallbacks (OCF only, net-profit proxy) must never be
//! presented as a measured free cash flow.

use serde_json::{json, Value};
use uzi_features::extract_features;

fn features_with(fin: Value) -> Value {
    let raw = json!({
        "ticker": "TEST.SZ",
        "dimensions": { "1_financials": { "data": fin } },
    });
    extract_features(&raw, &raw["dimensions"])
}

const NET_PROFIT: f64 = 11.74;

#[test]
fn measured_fcf_is_ocf_minus_capex() {
    let f = features_with(json!({
        "operating_cash_flow_yi": 13.47,
        "capex_yi": 7.47,
        "net_profit_history": [NET_PROFIT],
    }));

    assert_eq!(f["fcf_latest_yi"], json!(6.0));
    assert_eq!(f["fcf_positive"], json!(true));
    assert_eq!(f["fcf_known"], json!(true));
    assert_eq!(f["fcf_is_proxy"], json!(false));
    assert_eq!(f["capex_yi"], json!(7.47));
    assert_eq!(f["fcf_basis"], json!("ocf_minus_capex"));
}

#[test]
fn negative_fcf_is_not_positive() {
    let f = features_with(json!({
        "operating_cash_flow_yi": 2.0,
        "capex_yi": 5.0,
        "net_profit_history": [NET_PROFIT],
    }));

    assert_eq!(f["fcf_latest_yi"], json!(-3.0));
    assert_eq!(f["fcf_positive"], json!(false));
    assert_eq!(f["fcf_is_proxy"], json!(false));
}

#[test]
fn ocf_without_capex_is_marked_as_a_proxy() {
    let f = features_with(json!({
        "operating_cash_flow_yi": 13.47,
        "net_profit_history": [NET_PROFIT],
    }));

    assert_eq!(f["fcf_latest_yi"], json!(13.47));
    assert_eq!(f["fcf_positive"], json!(true));
    assert_eq!(f["fcf_known"], json!(true));
    assert_eq!(f["fcf_is_proxy"], json!(true));
    assert_eq!(f["fcf_basis"], json!("ocf_only"));
    assert_eq!(f["capex_yi"], Value::Null);
}

#[test]
fn no_cash_flow_data_falls_back_to_the_net_profit_proxy() {
    let f = features_with(json!({
        "net_profit_history": [NET_PROFIT],
    }));

    assert_eq!(f["fcf_latest_yi"], json!(9.39));
    assert_eq!(f["fcf_known"], json!(false));
    assert_eq!(f["fcf_is_proxy"], json!(true));
    assert_eq!(f["fcf_positive"], Value::Null);
    assert!(f.get("capex_yi").is_none());
    assert!(f.get("fcf_basis").is_none());
}
