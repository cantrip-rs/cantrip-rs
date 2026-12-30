use cantrip_api::*;
use cantrip_mechanics::{behold, permanents_with_subtype_you_control, regenerate, triggers};
use cantrip_oracle as oracle;

/// "Whenever Rhys attacks, you gain 1 life for each Elf you control." (CR 119.3, 608.2c): the Elves are counted as the trigger
/// resolves, Rhys among them if it is still on the battlefield. The Elf is read through the words of this creature (CR 612.2).
fn gain_life_per_elf_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let elf = g.words(item.object).subtype(Subtype::Elf);
    let elves = permanents_with_subtype_you_control(&*g, item.controller, elf) as i32;
    g.gain_life(item.controller, elves);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            gain_life_per_elf_you_control,
            "Whenever Rhys attacks, you gain 1 life for each Elf you control.",
        ),
        ability(cost("{B}").and(sacrifice(1, behold::elf)), regenerate::this_effect, "{B}, Sacrifice an Elf: Regenerate Rhys."),
    ],
    ..oracle::RHYS_THE_EXILED
};
