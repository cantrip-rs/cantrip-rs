use cantrip_api::*;
use cantrip_mechanics::{lands::sub, statics};
use cantrip_oracle as oracle;

fn all_lands(_: &dyn LayerQuery, _: ObjectId, _: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Land)
}

/// "Creatures without flying or islandwalk can't attack." (CR 508.1c, 702.14): only a creature with one of them attacks anything,
/// whoever controls it, judged as attackers are declared. "Island" in "islandwalk" is a word of this card's text (CR 612.2).
fn only_flyers_and_islandwalkers_attack(q: &dyn Query, asker: &Asker, attacker: ObjectId, _: Target) -> bool {
    let islandwalk = q.words(asker.source).keywords(Keywords::of(&[Keyword::Islandwalk]));
    let attacker = q.chars(attacker);
    attacker.has(Keyword::Flying) || attacker.keywords.0 & islandwalk.0 != 0
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Type,
        all_lands,
        statics::also_a::<{ sub(Subtype::Island) }>,
        "All lands are Islands in addition to their other types.",
    )],
    attack_rules: &[only_flyers_and_islandwalkers_attack],
    ..oracle::STORMTIDE_LEVIATHAN
};
