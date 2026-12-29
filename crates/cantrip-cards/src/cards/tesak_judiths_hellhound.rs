use cantrip_api::*;
use cantrip_mechanics::{lands, statics, triggers, unleash};
use cantrip_oracle as oracle;

/// "Creatures you control with counters on them have haste." (CR 613.1f, 702.10): counters of any kind.
fn your_creatures_with_counters(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_creatures(q, source, affected, so_far) && q.state().obj(affected).has_counters()
}

/// "Add {R} for each attacking creature." (CR 106.4, 608.2h): counted as the ability resolves (the ruling), Tesak itself among
/// them while it is attacking. An ability that triggers from an attack is no mana ability (CR 605.1b).
fn add_red_for_each_attacker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g.state().battlefield().to_vec().into_iter().filter(|&id| g.is_attacking(id)).count();
    g.add_mana(item.controller, Mana::R, count as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(unleash::enters),
    statics: &[
        unleash::CANT_BLOCK,
        unleash::others_cant_block::<{ lands::sub(Subtype::Dog) }>("Other Dogs you control can't block as long as they have +1/+1 counters on them."),
        static_ability(Layer::Ability, your_creatures_with_counters, statics::have_haste, "Creatures you control with counters on them have haste."),
    ],
    replacements: &[unleash::others_may_enter_with_a_counter::<{ lands::sub(Subtype::Dog) }>("Other Dogs you control have unleash.")],
    abilities: &[triggered(triggers::THIS_ATTACKS, add_red_for_each_attacker, "Whenever Tesak attacks, add {R} for each attacking creature.")],
    ..oracle::TESAK_JUDITHS_HELLHOUND
};
