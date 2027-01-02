use cantrip_api::*;
use cantrip_mechanics::{effects, rampage, targets};
use cantrip_oracle as oracle;

/// "Target card named Groffskithur from your graveyard": any card in the asker's own graveyard whose name is Groffskithur.
fn groffskithur_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[])
        && matches!(t, Target::Object(id) if q.chars(id).is_named("Groffskithur"))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        effects::may_return_first_target_to_hand,
        "Whenever this creature becomes blocked, you may return target card named Groffskithur from your graveyard to your hand.",
    )
    .targets(&[target(groffskithur_card_in_your_graveyard)])],
    ..oracle::GROFFSKITHUR
};
