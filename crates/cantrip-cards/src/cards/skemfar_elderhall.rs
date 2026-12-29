use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets, tokens};
use cantrip_oracle as oracle;

/// "Up to one target creature you don't control gets -2/-2 until end of turn. Create two 1/1 green Elf Warrior creature
/// tokens." (CR 611.2a, 111.1): with no target chosen the tokens are made all the same; with its only target illegal the ability
/// doesn't resolve (CR 608.2b, the ruling).
fn shrink_and_make_elves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<-2, -2>(g, item)?;
    g.end_sentence();
    tokens::create(g, item.controller, &tokens::ELF_WARRIOR, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::G), "{T}: Add {G}."),
        ability(
            cost("{2}{B}{B}{G}, {T}").and(SACRIFICE_THIS),
            shrink_and_make_elves,
            "{2}{B}{B}{G}, {T}, Sacrifice this land: Up to one target creature you don't control gets -2/-2 until end of turn. Create two 1/1 green Elf Warrior creature tokens. Activate only as a sorcery.",
        )
        .targets(&[targets::CREATURE_YOU_DONT_CONTROL.optional()])
        .sorcery_speed(),
    ],
    ..oracle::SKEMFAR_ELDERHALL
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELF_WARRIOR];
