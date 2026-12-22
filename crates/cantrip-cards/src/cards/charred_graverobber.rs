use cantrip_api::*;
use cantrip_mechanics::{effects, escape, outlaw, targets, triggers};
use cantrip_oracle as oracle;

/// "Target outlaw card from your graveyard" (CR 700.12): a card in its controller's graveyard that is an outlaw.
fn outlaw_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[]) && matches!(t, Target::Object(id) if outlaw::is_outlaw(&q.chars(id)))
}

pub static OUTLAW_CARD_IN_YOUR_GRAVEYARD: TargetSpec = target(outlaw_card_in_your_graveyard);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::return_first_target_to_hand,
        "When this creature enters, return target outlaw card from your graveyard to your hand.",
    )
    .targets(&[OUTLAW_CARD_IN_YOUR_GRAVEYARD])],
    ways: &[escape::way(mana("{3}{B}{B}"), 4, "Escape—{3}{B}{B}, Exile four other cards from your graveyard")],
    enters: Some(escape::escapes_with::<1>),
    ..oracle::CHARRED_GRAVEROBBER
};
