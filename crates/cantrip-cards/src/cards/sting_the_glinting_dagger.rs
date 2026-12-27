use cantrip_api::*;
use cantrip_mechanics::attach::{self, attached_object, equip};
use cantrip_mechanics::statics::{have_first_strike, have_haste, plus_pt};
use cantrip_mechanics::triggers::EACH_BEGINNING_OF_COMBAT;
use cantrip_oracle as oracle;

/// "As long as it's blocking or blocked by a Goblin or Orc" (CR 509.1g-h, 613.1f): the equipped creature, while one of the
/// creatures it blocks or that block it now is a Goblin or an Orc as the earlier layers leave it. The two words are read
/// through the Equipment's text (CR 612.2).
fn equipped_creature_facing_a_goblin_or_orc(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    if !attached_object(view, source, affected, so_far) {
        return false;
    }
    let words = view.words(source);
    let (goblin, orc) = (words.subtype(Subtype::Goblin), words.subtype(Subtype::Orc));
    view.state().blocks.iter().any(|b| {
        let other = if b.blocker == affected {
            b.attacker
        } else if b.attacker == affected {
            b.blocker
        } else {
            return false;
        };
        let chars = view.chars(other);
        chars.has_subtype(goblin) || chars.has_subtype(orc)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "At the beginning of each combat, untap equipped creature." (CR 507.1, 701.26b): every player's combat.
        triggered(EACH_BEGINNING_OF_COMBAT, attach::untap_enchanted, "At the beginning of each combat, untap equipped creature."),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_haste, "Equipped creature has haste."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Equipped creature gets +1/+1.").continues(),
        static_ability(
            Layer::Ability,
            equipped_creature_facing_a_goblin_or_orc,
            have_first_strike,
            "Equipped creature has first strike as long as it's blocking or blocked by a Goblin or Orc.",
        ),
    ],
    ..oracle::STING_THE_GLINTING_DAGGER
};
