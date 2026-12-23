use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets};
use cantrip_oracle as oracle;

/// "Target artifact card from a graveyard" (CR 115.1): any player's graveyard.
fn artifact_card_in_a_graveyard(q: &dyn Query, _: &Asker, t: Target) -> bool {
    targets::card_in_graveyard(q, t, &[CardType::Artifact])
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::exile_first_target_with_this, "Imprint \u{2014} {T}: Exile target artifact card from a graveyard.").targets(&[target(artifact_card_in_a_graveyard)])],
    statics: &[static_ability(Layer::Ability, statics::itself, statics::has_activated_abilities_of_cards_exiled_with_it, "This creature has all activated abilities of all cards exiled with it.")],
    ..oracle::MYR_WELDER
};
