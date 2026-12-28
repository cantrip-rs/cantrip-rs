use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "Destroy all nonland permanents." (CR 701.8a, 101.4): all of them at once, whoever controls them.
fn destroy_all_nonland(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let all: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
    g.destroy_all(&all);
    Ok(())
}

/// Ondu Skyruins, the land face (CR 712.3): "This land enters tapped." (CR 614.1c) and "{T}: Add {W}."
pub static BACK: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[mana_ability(TAP, add(Mana::W), "{T}: Add {W}.")],
    ..oracle::ONDU_SKYRUINS
};

pub static CARD: CardDef = CardDef { spell: spell(&[], destroy_all_nonland), back: Some(&BACK), ..oracle::ONDU_INVERSION };
