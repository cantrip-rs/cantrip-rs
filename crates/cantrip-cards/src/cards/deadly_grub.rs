use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers, vanishing};
use cantrip_oracle as oracle;

/// The 6/1 green Insect creature token with shroud (CR 702.18), made by Deadly Grub's dies ability.
pub static SHROUD_INSECT: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(6),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Shroud]),
    ..token!(Insect)
};

/// "When this creature dies, if it had no time counters on it, create a 6/1 green Insect creature token with shroud." (CR 111.1,
/// 603.4): one token, under the ability's controller, made as the Grub dies.
fn create_shroud_insect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SHROUD_INSECT, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(vanishing::enters::<3>),
    abilities: &[
        vanishing::UPKEEP,
        vanishing::LAST_REMOVED,
        triggered(triggers::THIS_DIES, create_shroud_insect, "When this creature dies, if it had no time counters on it, create a 6/1 green Insect creature token with shroud. (It can't be the target of spells or abilities.)")
            .condition(vanishing::had_no_time_counters),
    ],
    ..oracle::DEADLY_GRUB
};

pub static EXTRA: &[&CardDef] = &[&SHROUD_INSECT];
