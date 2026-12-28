use cantrip_api::*;
use cantrip_mechanics::{statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Exile up to three target land cards from your graveyard." (CR 115.1d, 406.3, 607.2a): those still legal (CR 608.2b),
/// exiled together and linked to this creature, which is what its other ability means by them.
fn exile_up_to_three_land_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = targets::legal_objects(g, item);
    g.exile_with(&cards, g.linked(item), false);
    Ok(())
}

/// Its static, "Creatures you control have all activated abilities of all land cards exiled with this creature" (CR 602.1,
/// 607.2a, 613.1f): only land cards are ever exiled with it, so the shared "of all cards exiled with it" gives theirs, a
/// basic land type's mana ability (CR 305.6) among them, the creature that has one being what it means by itself (the ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, exile_up_to_three_land_cards, "When this creature enters, exile up to three target land cards from your graveyard.")
        .targets(&[targets::LAND_CARD_IN_YOUR_GRAVEYARD.between(0, 3)])],
    statics: &[static_ability(Layer::Ability, statics::your_creatures, statics::has_activated_abilities_of_cards_exiled_with_it,"Creatures you control have all activated abilities of all land cards exiled with this creature.")],
    ..oracle::STEWARD_OF_THE_HARVEST
};
