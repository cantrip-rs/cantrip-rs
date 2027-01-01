use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets};
use cantrip_oracle as oracle;

/// "Enchant creature with another Aura attached to it" (CR 303.4a, 303.4b): a creature with an Aura attached to it other than
/// the Aura asking, which is `asker.source` (the spell being cast, or the Aura on the battlefield), whoever controls that Aura. One
/// asked about as it last was (`Game::could_enchant`, CR 608.2h) had one if an Aura enchanted it then: a card about to enter did not.
fn creature_with_another_aura(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.chars(id).is(CardType::Creature)
        && match q.state().last_known(id) {
            Some(last) => last.enchanted,
            None => attach::auras_attached_to(q, asker.source, id).iter().any(|&aura| aura != asker.source),
        })
}

/// "Enchanted creature ... has first strike, vigilance, and lifelink." (CR 604.1, 613.1f)
fn enchanted_creature_has_first_strike_vigilance_and_lifelink(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::FirstStrike).with(Keyword::Vigilance).with(Keyword::Lifelink);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(target(creature_with_another_aura)),
    statics: &[
        static_ability(
            Layer::Ability,
            attach::attached_object,
            enchanted_creature_has_first_strike_vigilance_and_lifelink,
            "Enchanted creature gets +3/+3 and has first strike, vigilance, and lifelink.",
        ),
        static_ability(
            Layer::PtModify,
            attach::attached_object,
            statics::plus_pt::<3, 3>,
            "Enchanted creature gets +3/+3 and has first strike, vigilance, and lifelink.",
        )
        .continues(),
    ],
    ..oracle::DAYBREAK_CORONET
};
