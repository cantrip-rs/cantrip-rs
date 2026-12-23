use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets, triggers};
use cantrip_oracle as oracle;

/// "Untap Grimgrin and put a +1/+1 counter on it" (CR 701.26b, 122.1): neither happens to a Grimgrin that has left the battlefield (CR
/// 400.7).
fn untap_and_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.untap(item.object);
    effects::plus_one_counter_on_this(g, item)
}

/// "Destroy target creature defending player controls, then put a +1/+1 counter on Grimgrin" (CR 701.8a, 608.2c): the counter goes on
/// also when the creature survives (indestructible, regenerated), and not when the target is illegal, as nothing resolves (CR 608.2b).
fn destroy_target_then_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    effects::plus_one_counter_on_this(g, item)
}

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::DoesNotUntap]),
    enters: Some(mana::enters_tapped),
    abilities: &[
        ability(
            sacrifice(1, targets::filters::another_creature),
            untap_and_grow,
            "Sacrifice another creature: Untap Grimgrin and put a +1/+1 counter on it.",
        ),
        triggered(
            triggers::THIS_ATTACKS_SUBJECT,
            destroy_target_then_grow,
            "Whenever Grimgrin attacks, destroy target creature defending player controls, then put a +1/+1 counter on Grimgrin.",
        )
        .targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS]),
    ],
    ..oracle::GRIMGRIN_CORPSE_BORN
};
