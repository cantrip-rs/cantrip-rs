use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a noncreature spell, create a tapped Treasure token and put a plan counter on this enchantment."
/// (CR 111.10a, 122.6) The counter goes only on the enchantment that triggered, if it is still there (CR 400.7).
fn treasure_and_plan(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped_treasure(g, item.controller)?;
    g.add_counters(item.object, CounterKind::Plan, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::NONCREATURE_SPELL_YOU_CAST, treasure_and_plan, "Whenever you cast a noncreature spell, create a tapped Treasure token and put a plan counter on this enchantment."),
        triggered(
            when_asked(EventMask::COUNTERS, triggers::nth_counter_put_on_this::<{ CounterKind::Plan as u8 }, 4>),
            effects::sacrifice_this_when_you_do,
            "When the fourth plan counter is put on this enchantment, sacrifice it. When you do, it deals 7 damage divided as you choose among one or two targets.",
        ),
    ],
    delayed: &[delayed_trigger(effects::damage_divided_among_targets, "When you do, it deals 7 damage divided as you choose among one or two targets.")
        .targets(&[targets::ANY.between(1, 2)])
        .divide(Divide { total: 7, reads: None })],
    ..oracle::DEATH_TO_OUR_ENEMIES
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
