use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{grant_delayed_ability, have_vigilance, plus_pt};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "As long as this Equipment is attached to a creature" (CR 611.3a, 301.5): the permanent it is attached to is a creature now.
fn attached_to_a_creature(q: &dyn Query, asker: &Asker) -> bool {
    q.attached_to(asker.source).is_some_and(|host| q.chars(host).is(CardType::Creature))
}

/// "Has vigilance and \"{T}: Add {G}.\"" (CR 613.1f): one effect in layer 6. The mana ability is the creature's own, so its
/// controller adds the mana (CR 113.8), and {T} waits for summoning sickness to pass (CR 302.6).
fn have_vigilance_and_the_mana_ability(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    have_vigilance(view, source, chars);
    grant_delayed_ability(view, source, chars);
}

const TEXT: &str = "Equipped creature gets +2/+2 and has vigilance and \"{T}: Add {G}.\"";

pub static CARD: CardDef = CardDef {
    // "You may look at the top card of your library any time. As long as this Equipment is attached to a creature, you may
    // cast creature spells from the top of your library." (CR 401.5, 601.3)
    play_rules: &[
        PlayRule::LookAtLibraryTop,
        PlayRule::While(attached_to_a_creature, &[PlayRule::LibraryTopSpells(targets::filters::creature, None)]),
    ],
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    delayed: &[mana_ability(TAP, add(Mana::G), "{T}: Add {G}.")],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_vigilance_and_the_mana_ability, TEXT),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 2>, TEXT).continues(),
    ],
    ..oracle::SUMMONING_MATERIA
};
