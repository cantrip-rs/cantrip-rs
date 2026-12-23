use cantrip_api::*;
use cantrip_mechanics::{effects, mana, same_name, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a land with the same name as the exiled card is tapped for mana, its controller adds one mana of any type that land
/// produced" (CR 106.12a, 201.2, 607.2a): any player's land with a name of the card exiled with this, about the land's controller.
fn land_named_as_the_exiled_card_tapped(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let (land, _, produced) = mana::land_tapped_for_mana(q, event)?;
    if !q.exiled_with(q.linked_to(asker)).into_iter().any(|card| same_name(q, land, card)) {
        return None;
    }
    mana::that_land_produced(land, q.controller(land), produced)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::may_exile_first_target_with_this, "Imprint \u{2014} When this artifact enters, you may exile target land you control.")
            .targets(&[targets::LAND_YOU_CONTROL]),
        triggered(
            when_asked(EventMask::TAPPED_FOR_MANA, land_named_as_the_exiled_card_tapped),
            mana::add_one_mana_of_any_type_that_land_produced,
            "Whenever a land with the same name as the exiled card is tapped for mana, its controller adds one mana of any type that land produced.",
        )
        .mana_ability(TriggeredMana::OneOfProduced),
    ],
    ..oracle::EXTRAPLANAR_LENS
};
