use cantrip_api::*;
use cantrip_mechanics::attach::is_enchanted_or_equipped;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Whenever another nontoken creature you control dies, if it was enchanted or equipped" (CR 603.4, 603.10a): what was attached
/// to the creature is looked back on as it last was on the battlefield, an Aura or Equipment that left with it included. That is
/// a fact about the past, so it cannot have changed when the ability resolves and is not asked again.
fn another_enchanted_or_equipped_nontoken_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::another_nontoken_creature_you_control_dies_about_it(q, me, event)?;
    is_enchanted_or_equipped(q, fired.subject.object()?).then_some(fired)
}

/// "Creature tokens you control that are enchanted or equipped" (CR 111.1, 613.4c), once for each token however many Auras and
/// Equipment it has, whoever controls those (the rulings).
fn enchanted_or_equipped_creature_tokens_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_creature_tokens(q, source, affected, so_far)
        && (statics::enchanted_creatures_you_control(q, source, affected, so_far) || statics::equipped_creatures_you_control(q, source, affected, so_far))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_enchanted_or_equipped_nontoken_creature_you_control_dies),
        effects::return_what_it_became_to_hand,
        "Whenever another nontoken creature you control dies, if it was enchanted or equipped, return it to its owner's hand.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        enchanted_or_equipped_creature_tokens_you_control,
        statics::plus_pt::<1, 1>,
        "Creature tokens you control that are enchanted or equipped get +1/+1.",
    )],
    ..oracle::KOLL_THE_FORGEMASTER
};
