use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// The whole cost is paid as one payment (CR 601.2h): tap this artifact, pay 2 life, discard a card, and sacrifice a creature.
/// Sorcery speed (CR 602.5d), so it is activated only in a main phase with an empty stack.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(Cost::pay_life(2))
            .and(discard(1, targets::filters::any))
            .and(Cost::sacrifice(1, targets::filters::creature)),
        tokens::create_a_demon,
        "{T}, Pay 2 life, Discard a card, Sacrifice a creature: Create a 5/5 black Demon creature token with flying. Activate only as a sorcery.",
    )
    .sorcery_speed()],
    ..oracle::BLOODSOAKED_ALTAR
};

pub static EXTRA: &[&CardDef] = &[&tokens::DEMON];
