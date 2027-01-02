use cantrip_api::*;
use cantrip_mechanics::{keywords_they_have, lands, triggers};
use cantrip_oracle as oracle;

/// "Majestic Myriarch's power and toughness are each equal to twice the number of creatures you control" (CR 604.3, layer 7a): a
/// characteristic-defining ability over the creatures you control, the Myriarch among them while it is one (CR 109.5 for "you").
fn power_and_toughness_twice_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let twice = 2 * lands::count_you_control(q, source, &|c| c.is(CardType::Creature));
    chars.power = Some(twice);
    chars.toughness = Some(twice);
}

/// The keywords the second ability names, in its printed order.
const NAMED_KEYWORDS: Keywords = Keywords::of(&[
    Keyword::Flying,
    Keyword::FirstStrike,
    Keyword::DoubleStrike,
    Keyword::Deathtouch,
    Keyword::Haste,
    Keyword::Hexproof,
    Keyword::Indestructible,
    Keyword::Lifelink,
    Keyword::Menace,
    Keyword::Reach,
    Keyword::Trample,
    Keyword::Vigilance,
]);

/// "This creature gains flying until end of turn if you control a creature with flying. The same is true for ..." (CR 608.2h,
/// 611.2a): each named keyword a creature you control has as this resolves is given to this creature; what those creatures gain or
/// lose later changes nothing. A variant of one is gained as that variant (the ruling).
fn gains_the_keywords_of_creatures_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let found = keywords_they_have::of_creatures_controlled_by(g, item.controller, NAMED_KEYWORDS);
    keywords_they_have::gain_until_end_of_turn(g, item.object, item.object, found);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_twice_creatures_you_control,
        "Majestic Myriarch's power and toughness are each equal to twice the number of creatures you control.",
    )
    .lost_pt(0, 0)],
    abilities: &[triggered(
        triggers::EACH_BEGINNING_OF_COMBAT,
        gains_the_keywords_of_creatures_you_control,
        "At the beginning of each combat, this creature gains flying until end of turn if you control a creature with flying. The same is true for first strike, double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace, reach, trample, and vigilance.",
    )],
    ..oracle::MAJESTIC_MYRIARCH
};
