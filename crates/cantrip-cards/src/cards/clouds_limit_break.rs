use cantrip_api::*;
use cantrip_mechanics::{effects, select, targets, tiered};
use cantrip_oracle as oracle;

/// Omnislash: "Destroy all tapped creatures." (CR 701.8a): every one at once.
fn destroy_all_tapped(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let tapped: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.obj(id).tapped).collect();
    g.destroy_all(&tapped);
    Ok(())
}

const MODES: &[ModeDef] = &[
    mode(effects::destroy_first_target, "Cross-Slash \u{2014} {0} \u{2014} Destroy target tapped creature.")
        .targets(&[targets::TAPPED_CREATURE])
        .cost(mana("{0}")),
    mode(effects::destroy_each_target, "Blade Beam \u{2014} {1} \u{2014} Destroy any number of target tapped creatures with different controllers.")
        .targets(&[targets::TAPPED_CREATURE.between(0, TargetSpec::ANY_NUMBER).together(select::CONTROLLED_BY_DIFFERENT_PLAYERS)])
        .cost(mana("{1}")),
    mode(destroy_all_tapped, "Omnislash \u{2014} {3}{W} \u{2014} Destroy all tapped creatures.").cost(mana("{3}{W}")),
];

static MODAL: ModalDef = tiered::modal(MODES);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::CLOUDS_LIMIT_BREAK };
