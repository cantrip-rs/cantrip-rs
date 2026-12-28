use cantrip_api::*;
use cantrip_mechanics::{attach::attached_creature_of_color, statics, targets};
use cantrip_oracle as oracle;

const WHITE: u8 = Color::White as u8;
const BLUE: u8 = Color::Blue as u8;

/// "... and can't be blocked" of the blue sentence (CR 509.1b): a rule of the Aura's about the creature, no ability the
/// creature has (CR 113.1a), so it holds though the creature loses its abilities. Blue is read through this Aura's words
/// (CR 612.2).
fn blue_enchanted_creature_cant_be_blocked(q: &dyn Query, source: ObjectId, _: ObjectId, attacker: ObjectId) -> bool {
    q.state().obj(source).attached_to != Some(attacker) || !q.chars(attacker).colors.has(q.words(source).color(Color::Blue))
}

/// Each sentence applies on its own, so a creature of both colors gets both (the ruling, 2008-05-01). The white one is one
/// effect in layers 6 and 7c (CR 613.6).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Ability, attached_creature_of_color::<WHITE>, statics::have_lifelink, "As long as enchanted creature is white, it gets +1/+1 and has lifelink."),
        static_ability(Layer::PtModify, attached_creature_of_color::<WHITE>, statics::plus_pt::<1, 1>, "As long as enchanted creature is white, it gets +1/+1 and has lifelink.")
            .continues(),
        static_ability(Layer::PtModify, attached_creature_of_color::<BLUE>, statics::plus_pt::<1, 1>, "As long as enchanted creature is blue, it gets +1/+1 and can't be blocked."),
    ],
    block_rules: &[blue_enchanted_creature_cant_be_blocked],
    ..oracle::STEEL_OF_THE_GODHEAD
};
