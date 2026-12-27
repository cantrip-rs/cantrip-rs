use cantrip_api::*;
use cantrip_mechanics::tokens::create_food;
use cantrip_mechanics::{effects, lands, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature enters or attacks, exile up to one target card from a graveyard and create a Food token." The card is
/// exiled with the Brewmaster (CR 607.2a). The Food is made whether or not a target was chosen (CR 111.10b); an ability whose
/// only target is illegal does not resolve at all (CR 608.2b).
fn exile_and_create_food(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_first_target_with_this(g, item)?;
    create_food(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        exile_and_create_food,
        "Whenever this creature enters or attacks, exile up to one target card from a graveyard and create a Food token.",
    )
    .targets(&[targets::CARD_IN_A_GRAVEYARD.optional()])],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ lands::sub(Subtype::Food) }>,
        statics::has_activated_abilities_of_creature_cards_exiled_with_it,
        "Foods you control have all activated abilities of all creature cards exiled with Hazel's Brewmaster.",
    )],
    ..oracle::HAZELS_BREWMASTER
};
