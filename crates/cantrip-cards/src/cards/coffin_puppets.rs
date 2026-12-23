use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets::filters, your_upkeep};
use cantrip_oracle as oracle;

/// "Activate only during your upkeep and only if you control a Swamp." (CR 602.5)
fn your_upkeep_and_you_control_a_swamp(q: &dyn Query, asker: &Asker) -> bool {
    your_upkeep(q, asker) && statics::you_control_a::<{ lands::sub(Subtype::Swamp) }>(q, asker)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(2, filters::land),
        effects::return_this_card_to_battlefield,
        "Sacrifice two lands: Return this card from your graveyard to the battlefield. Activate only during your upkeep and only if you control a Swamp.",
    )
    .condition(your_upkeep_and_you_control_a_swamp)
    .from(ZoneKind::Graveyard)],
    ..oracle::COFFIN_PUPPETS
};
