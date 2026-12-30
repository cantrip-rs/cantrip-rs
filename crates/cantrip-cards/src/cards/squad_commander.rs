use cantrip_api::*;
use cantrip_mechanics::{effects, party, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 white Kor Warrior creature token for each creature in your party." (CR 700.8, 608.2h): the party as the ability
/// resolves, this creature in it if it is still there.
fn one_for_each_in_your_party(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = party::size(g, item.controller);
    tokens::create(g, item.controller, &tokens::KOR_WARRIOR, n)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            one_for_each_in_your_party,
            "When this creature enters, create a 1/1 white Kor Warrior creature token for each creature in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)",
        ),
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            effects::creatures_you_control_get_and_gain::<1, 0, { Keywords::of(&[Keyword::Indestructible]).0 }>,
            "At the beginning of combat on your turn, if you have a full party, creatures you control get +1/+0 and gain indestructible until end of turn.",
        )
        .condition(party::you_have_a_full_party),
    ],
    ..oracle::SQUAD_COMMANDER
};

pub static EXTRA: &[&CardDef] = &[&tokens::KOR_WARRIOR];
