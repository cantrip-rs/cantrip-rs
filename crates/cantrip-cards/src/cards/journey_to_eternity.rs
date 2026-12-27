use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Return it to the battlefield under your control, then return this card to the battlefield transformed under your control" (CR
/// 712.11a, 110.2a): the creature first, whoever owns it, then the Aura as the card it became in its owner's graveyard after that
/// creature left (CR 400.7f). Each returns only if it is still the card it became there (CR 400.7), whatever becomes of the other.
fn return_it_then_return_this_transformed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    effects::return_what_it_became_under(g, creature, item.controller, &[])?;
    for card in g.found_aura_after_enchanted_left(item.object, creature) {
        g.put_onto_battlefield_transformed(card, item.controller, false)?;
    }
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(
            cost("{3}{B}{G}, {T}"),
            effects::return_first_target_to_battlefield,
            "{3}{B}{G}, {T}: Return target creature card from your graveyard to the battlefield.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::ATZAL_CAVE_OF_ETERNITY
};

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_YOU_CONTROL),
    abilities: &[triggered(
        triggers::ATTACHED_CREATURE_DIES_ABOUT_IT,
        return_it_then_return_this_transformed,
        "When enchanted creature dies, return it to the battlefield under your control, then return this card to the battlefield transformed under your control.",
    )],
    back: Some(&BACK),
    ..oracle::JOURNEY_TO_ETERNITY
};
