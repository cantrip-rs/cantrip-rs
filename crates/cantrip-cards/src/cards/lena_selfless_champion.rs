use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 white Soldier creature token for each nontoken creature you control": counted as this resolves (the ruling),
/// Lena among them if she is still there.
fn a_soldier_per_nontoken_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature) && !g.obj(id).token).count();
    tokens::create(g, item.controller, &tokens::SOLDIER, count as u32)?;
    Ok(())
}

/// "Creatures you control with power less than Lena's power gain indestructible until end of turn": Lena's power as she last
/// existed (the ruling, CR 608.2h), and the creatures that qualify as this resolves (CR 611.2c).
fn smaller_creatures_gain_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lenas = targets::power_or_last_known(g, item.object);
    effects::creatures_you_control_where_gain(g, item, &[Keyword::Indestructible], |g, id| g.chars(id).power.is_some_and(|p| i32::from(p) < lenas));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            a_soldier_per_nontoken_creature,
            "When Lena enters, create a 1/1 white Soldier creature token for each nontoken creature you control.",
        ),
        ability(
            SACRIFICE_THIS,
            smaller_creatures_gain_indestructible,
            "Sacrifice Lena: Creatures you control with power less than Lena's power gain indestructible until end of turn.",
        ),
    ],
    ..oracle::LENA_SELFLESS_CHAMPION
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
