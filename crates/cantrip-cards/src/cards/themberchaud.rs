use cantrip_api::*;
use cantrip_mechanics::{effects, exert, permanents_with_subtype_you_control, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "He deals X damage to each other creature without flying and each player, where X is the number of Mountains you control."
/// (CR 608.2c, 120.2): the Mountains, the subtype read through the words of the text (CR 612), and the creatures are those there
/// as the ability resolves, and all the damage is dealt together, to its controller too.
fn deals_damage_equal_to_your_mountains(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mountain = g.words(item.object).subtype(Subtype::Mountain);
    let x = permanents_with_subtype_you_control(g, item.controller, mountain) as u32;
    let mut hits: Vec<(ObjectId, Target, u32)> = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&id| id != item.object && !g.chars(id).keywords.has(Keyword::Flying))
        .map(|id| (item.object, Target::Object(id), x))
        .collect();
    hits.extend(g.state().apnap().map(|p| (item.object, Target::Player(p), x)));
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            deals_damage_equal_to_your_mountains,
            "When Themberchaud enters, he deals X damage to each other creature without flying and each player, where X is the number of Mountains you control.",
        ),
        exert::as_it_attacks(
            effects::this_gains_flying,
            "You may exert Themberchaud as he attacks. When you do, he gains flying until end of turn.",
        ),
    ],
    ..oracle::THEMBERCHAUD
};
