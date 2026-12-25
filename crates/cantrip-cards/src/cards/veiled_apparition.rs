use cantrip_api::*;
use cantrip_mechanics::effects::{becomes_creature_for_good, sacrifice_this_unless_pay, CreatureForm, this_is_an_enchantment};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "It becomes a 3/3 Illusion creature with flying and "At the beginning of your upkeep, sacrifice this creature unless you pay
/// {1}{U}."" (CR 205.1a, 613.1f).
fn becomes_a_3_3_illusion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let upkeep = AbilityRef::delayed(item.ability.card, 0);
    becomes_creature_for_good(g, item, &CreatureForm::new(3, 3, &[Subtype::Illusion]).with(&[Keyword::Flying]).with_ability(upkeep))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell),
        becomes_a_3_3_illusion,
        "When an opponent casts a spell, if this permanent is an enchantment, it becomes a 3/3 Illusion creature with flying and \"At the beginning of your upkeep, sacrifice this creature unless you pay {1}{U}.\"",
    )
    .condition(this_is_an_enchantment)],
    delayed: &[triggered(
        triggers::YOUR_UPKEEP,
        |g, item| sacrifice_this_unless_pay(g, item, cost("{1}{U}")),
        "At the beginning of your upkeep, sacrifice this creature unless you pay {1}{U}.",
    )],
    ..oracle::VEILED_APPARITION
};
