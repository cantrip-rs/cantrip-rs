use cantrip_api::*;
use cantrip_api::select::{set_part, Choice, LargestFn, Part, SelectFn, Verdict};
use cantrip_mechanics::{destroy_target_no_regen, select, targets};
use cantrip_oracle as oracle;

/// "A Swamp", and "a snow Swamp" where `snow` (CR 205.4g, 205.3i), Swamp read through the words of this card's text (CR 612.2).
fn is_swamp(q: &dyn Query, source: ObjectId, id: ObjectId, snow: bool) -> bool {
    q.chars(id).has_subtype(q.words(source).subtype(Subtype::Swamp)) && (!snow || q.chars(id).supertypes.snow)
}

/// What either half of "a creature and a Swamp" may be.
fn creature_or_swamp<const SNOW: bool>(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    (0..2).any(|half| fits(q, asker.source, id, half, SNOW))
}

/// Whether `id` may be the creature (`half` 0) or the Swamp (`half` 1).
fn fits(q: &dyn Query, source: ObjectId, id: ObjectId, half: usize, snow: bool) -> bool {
    if half == 0 { q.chars(id).is(CardType::Creature) } else { is_swamp(q, source, id, snow) }
}

fn creature_and_swamp<const SNOW: bool>(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    select::one_card_to_a_slot(choice, 2, |id, half| fits(q, choice.source, id, half, SNOW))
}

fn largest_creature_and_swamp<const SNOW: bool>(q: &dyn Query, choice: &Choice, _: u32) -> Vec<ObjectId> {
    select::largest_one_card_to_a_slot(choice, 2, |id, half| fits(q, choice.source, id, half, SNOW))
}

static A_CREATURE_AND_A_SWAMP: Part = set_part(&(creature_and_swamp::<false> as SelectFn), &(largest_creature_and_swamp::<false> as LargestFn), 0, "a creature and a Swamp");
static A_CREATURE_AND_A_SNOW_SWAMP: Part = set_part(&(creature_and_swamp::<true> as SelectFn), &(largest_creature_and_swamp::<true> as LargestFn), 0, "a creature and a snow Swamp");

/// "Destroy target [creature]. It can't be regenerated" (CR 701.8a, 701.19c).
fn destroy_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target_no_regen(g, item, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            // One sacrifice of two permanents (CR 701.21a, 118.3), a land that is a creature one half of it or the other.
            TAP.and(sacrifice_together(2, creature_or_swamp::<false>, &A_CREATURE_AND_A_SWAMP)),
            destroy_it,
            "{T}, Sacrifice a creature and a Swamp: Destroy target nonartifact creature. It can't be regenerated.",
        )
        .targets(&[targets::NONARTIFACT_CREATURE]),
        ability(
            TAP.and(sacrifice_together(2, creature_or_swamp::<true>, &A_CREATURE_AND_A_SNOW_SWAMP)),
            destroy_it,
            "{T}, Sacrifice a creature and a snow Swamp: Destroy target creature. It can't be regenerated.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::VISCERID_DRONE
};
