use cantrip_api::*;
use cantrip_mechanics::{effects, targets, top_of_library, triggers};
use cantrip_oracle as oracle;

const TRANSFORM: Question = Question::new("TransformVancesBlastingCannons", "transform Vance's Blasting Cannons?", "It becomes Spitfire Bastion", "Transform", "Don't transform");

/// "Exile the top card of your library. If it's a nonland card, you may cast that card this turn." (CR 406.3, 601.3, 611.2a): face up,
/// at its usual cost and timing, whatever becomes of this enchantment; not cast, it stays in exile.
fn exile_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let top = top_of_library(g, you, 1);
    for card in g.exile_all(&top) {
        if g.obj(card).zone.is(ZoneKind::Exile) && !g.chars(card).is(CardType::Land) {
            g.allow_play(card, you, PlayGrant { expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
        }
    }
    Ok(())
}

/// "You may transform Vance's Blasting Cannons." Nothing if it has left (CR 400.7) or has transformed since the ability went on the
/// stack (CR 701.27g).
fn may_transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&TRANSFORM))? {
        g.transform_by(item.object, item)?;
    }
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::R), "{T}: Add {R}."),
        ability(cost("{2}{R}, {T}"), effects::damage_first_target::<3>, "{2}{R}, {T}: Spitfire Bastion deals 3 damage to any target.")
            .targets(&[targets::ANY]),
    ],
    ..oracle::SPITFIRE_BASTION
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            exile_the_top_card,
            "At the beginning of your upkeep, exile the top card of your library. If it's a nonland card, you may cast that card this turn.",
        ),
        triggered(
            triggers::YOU_CAST_YOUR_THIRD_SPELL,
            may_transform,
            "Whenever you cast your third spell in a turn, you may transform Vance's Blasting Cannons.",
        ),
    ],
    back: Some(&BACK),
    ..oracle::VANCES_BLASTING_CANNONS
};
