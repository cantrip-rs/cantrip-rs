use cantrip_api::*;
use cantrip_mechanics::{ravenous, tokens, triggers};
use cantrip_oracle as oracle;

/// "Spawn Termagants \u{2014} Whenever this creature deals combat damage to a player, create that many 1/1 green Tyranid creature
/// tokens" (CR 111.4, 510.2): as many as the damage it really dealt to that player (`.damage_amount()`), in one event. The
/// trigger fires only for damage above 0.
fn create_that_many_tyranids(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &tokens::TYRANID, item.matched_damage_amount(), false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(ravenous::enters),
    abilities: &[
        ravenous::draw_trigger("When Tervigon enters, if X is 5 or more, draw a card."),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            create_that_many_tyranids,
            "Spawn Termagants \u{2014} Whenever this creature deals combat damage to a player, create that many 1/1 green Tyranid creature tokens.",
        )
        .damage_amount(),
    ],
    ..oracle::TERVIGON
};

pub static EXTRA: &[&CardDef] = &[&tokens::TYRANID];
