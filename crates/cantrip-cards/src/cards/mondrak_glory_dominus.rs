use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::replacements::DOUBLE_TOKENS;
use cantrip_mechanics::targets::filters;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "If one or more tokens would be created under your control, twice that many of those tokens are created instead."
    replacements: &[DOUBLE_TOKENS],
    abilities: &[ability(
        // "Sacrifice two other artifacts and/or creatures" (CR 701.21a): two of its controller's artifacts or creatures, never
        // Mondrak itself.
        cost("{1}{W/P}{W/P}").and(sacrifice(2, filters::another_creature_or_artifact)),
        // "Put an indestructible counter on Mondrak." (CR 122.1b): nothing once it has left the battlefield (CR 400.7).
        effects::counters_on_self::<{ CounterKind::Indestructible as usize }, 1>,
        "{1}{W/P}{W/P}, Sacrifice two other artifacts and/or creatures: Put an indestructible counter on Mondrak. ({W/P} can be paid with either {W} or 2 life.)",
    )],
    ..oracle::MONDRAK_GLORY_DOMINUS
};
