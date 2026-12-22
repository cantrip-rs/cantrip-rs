use cantrip_api::*;
use cantrip_mechanics::scavenge;
use cantrip_oracle as oracle;

/// "Boneyard Mycodrax's power and toughness are each equal to the number of other creature cards in your graveyard." (CR 604.3,
/// layer 7a): a characteristic-defining ability setting both. "Your" is the controller's graveyard on the battlefield and, for
/// the card in a graveyard, its owner's (CR 109.5), so the count reads the graveyard the card is in. "Other" leaves the card
/// itself out even though it is a creature card there; a creature token that died is no card (CR 108.2b). Scavenge uses the power it had in the graveyard (CR 702.97a).
fn power_and_toughness_are_other_creature_cards_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let count = q
        .state()
        .graveyard_cards(q.controller(source))
        .filter(|&id| id != source && q.chars(id).is(CardType::Creature))
        .count() as i32;
    chars.power = Some(count);
    chars.toughness = Some(count);
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_are_other_creature_cards_in_your_graveyard,
        "Boneyard Mycodrax's power and toughness are each equal to the number of other creature cards in your graveyard.",
    )
    .lost_pt(0, 0)],
    abilities: &[scavenge::ability(
        mana("{4}{B}"),
        "Scavenge {4}{B} ({4}{B}, Exile this card from your graveyard: Put a number of +1/+1 counters equal to this card's power on target creature. Scavenge only as a sorcery.)",
    )],
    ..oracle::BONEYARD_MYCODRAX
};
