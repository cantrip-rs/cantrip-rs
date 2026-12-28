use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets};
use cantrip_oracle as oracle;

/// "Other Zombie creatures get +1/+1" (CR 613.4c): whoever controls them, the word read through this card's text (CR 612.2).
fn other_zombie_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &Chars) -> bool {
    chars.is(CardType::Creature) && statics::other_of_subtype::<{ lands::sub(Subtype::Zombie) }>(q, source, affected, chars)
}

/// "Target Zombie card from your graveyard" (CR 115.1, 205.3m): a creature card or not, as long as it is a Zombie.
fn zombie_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Zombie])
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, other_zombie_creatures, statics::plus_pt::<1, 1>, "Other Zombie creatures get +1/+1.")],
    abilities: &[ability(cost("{1}{B}, {T}"), effects::return_first_target_to_hand, "{1}{B}, {T}: Return target Zombie card from your graveyard to your hand.")
        .targets(&[target(zombie_card_in_your_graveyard)])],
    ..oracle::LORD_OF_THE_UNDEAD
};
