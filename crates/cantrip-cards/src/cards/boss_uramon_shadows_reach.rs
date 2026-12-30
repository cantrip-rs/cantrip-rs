use cantrip_api::*;
use cantrip_mechanics::tokens::{self, RAT_ROGUE};
use cantrip_mechanics::triggers::ninja_or_rogue_you_control_deal_combat_damage_to_player;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "Attacking Ninjas and Rogues you control" (CR 506.4, 613.1f): each creature type read through this card's words (CR 612.2).
fn attacking_ninja_or_rogue_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::attacking_of_subtype_you_control::<{ lands::sub(Subtype::Ninja) }>(q, source, affected, so_far)
        || statics::attacking_of_subtype_you_control::<{ lands::sub(Subtype::Rogue) }>(q, source, affected, so_far)
}

/// "Create a 1/1 black Rat Rogue creature token." (CR 111.1)
fn create_a_rat_rogue(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &RAT_ROGUE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, attacking_ninja_or_rogue_you_control, statics::have_deathtouch, "Attacking Ninjas and Rogues you control have deathtouch.")],
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, ninja_or_rogue_you_control_deal_combat_damage_to_player),
        create_a_rat_rogue,
        "Whenever one or more Ninjas and/or Rogues you control deal combat damage to a player, create a 1/1 black Rat Rogue creature token.",
    )
    .sums_per_subject()],
    ..oracle::BOSS_URAMON_SHADOWS_REACH
};

pub static EXTRA: &[&CardDef] = &[&RAT_ROGUE];
