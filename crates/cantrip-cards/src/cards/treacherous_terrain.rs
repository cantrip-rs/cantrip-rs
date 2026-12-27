use cantrip_api::*;
use cantrip_mechanics::{lands_you_control, typecycling};
use cantrip_oracle as oracle;

/// "Deals damage to each opponent equal to the number of lands that player controls." Each opponent's count is taken as the spell
/// resolves, before any damage is dealt, and all the damage is dealt together (CR 608.2h, 120.2, 101.4).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let hits: Vec<_> = g
        .state()
        .apnap()
        .filter(|p| opponents.contains(p))
        .map(|p| (item.object, Target::Player(p), lands_you_control(g, p) as u32))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    abilities: &[typecycling::basic_landcycling(
        mana("{2}"),
        "Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)",
    )],
    ..oracle::TREACHEROUS_TERRAIN
};
