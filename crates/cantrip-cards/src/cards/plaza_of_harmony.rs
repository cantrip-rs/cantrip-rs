use cantrip_api::*;
use cantrip_mechanics::{effects, lands, mana, triggers};
use cantrip_oracle as oracle;

/// "Add one mana of any type that a Gate you control could produce." (CR 106.7, 106.1b): colorless among the types, whatever the Gates'
/// costs and whether or not they are tapped (the rulings). "Gate" is a word (CR 612.2).
fn add_a_type_your_gates_could_produce(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let gate = g.words(asker.source).subtype(Subtype::Gate);
    let gates: Vec<ObjectId> = g.permanents_of(asker.controller).into_iter().filter(|&id| g.chars(id).has_subtype(gate)).collect();
    if let Some(mana) = mana::choose_a_type_these_could_produce(g, asker, &gates)? {
        g.add_mana(asker.controller, mana, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::gain_life_amount::<3>, "When this land enters, if you control two or more Gates, you gain 3 life.")
            .condition(triggers::you_control_two_or_more::<{ lands::sub(Subtype::Gate) }>),
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(TAP, add_by(add_a_type_your_gates_could_produce), "{T}: Add one mana of any type that a Gate you control could produce."),
    ],
    ..oracle::PLAZA_OF_HARMONY
};
