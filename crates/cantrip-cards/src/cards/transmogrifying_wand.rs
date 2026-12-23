use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// The 2/4 white Ox creature token the Wand makes; its text names no token name, so it is `token!` (CR 111.4).
pub static OX: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(4),
    ..token!(Ox)
};

/// "Destroy target creature. Its controller creates a 2/4 white Ox creature token." (CR 701.8a, 608.2h): the Ox is
/// made though the creature was not destroyed (indestructible), for whoever controlled it.
fn destroy_and_give_ox(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_and_its_controller_creates(g, item, &OX)
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters::<{ CounterKind::Charge as usize }, 3>),
    abilities: &[ability(cost("{1}").and(TAP).and(remove_counters(CounterKind::Charge, 1)), destroy_and_give_ox,
        "{1}, {T}, Remove a charge counter from this artifact: Destroy target creature. Its controller creates a 2/4 white Ox creature token. Activate only as a sorcery.")
        .targets(&[targets::CREATURE])
        .sorcery_speed()],
    ..oracle::TRANSMOGRIFYING_WAND
};

pub static EXTRA: &[&CardDef] = &[&OX];
