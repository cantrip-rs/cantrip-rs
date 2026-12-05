//! Tamiyo's Notebook, the token Tamiyo, Compleated Sage's -7 creates, has no mana cost rather than a mana cost of {0}
//! (CR 111.3): the text that makes it gives it none.

#[test]
fn tamiyos_notebook_has_no_mana_cost() {
    let cards = cantrip_cards::all();
    let notebook = cards.iter().find(|card| card.name == "Tamiyo's Notebook").unwrap();
    assert!(!notebook.has_cost, "the token has no mana cost");
}
