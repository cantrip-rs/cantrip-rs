use cantrip_api::*;
use cantrip_mechanics::{effects, fight, select, targets, triggers};
use cantrip_oracle as oracle;

const A_FOREST: select::Selection = select::Selection::of(select::up_to(1), &[select::FOREST]).called("Forest");

/// "You may sacrifice a Forest. If you sacrifice a snow Forest this way, this creature gains trample until end of turn. If you don't
/// sacrifice a Forest, sacrifice this creature and it deals 7 damage to you" (CR 608.2c, 701.21a, 120.3): whether the Forest was snow is
/// read as it last was on the battlefield (CR 608.2h). The damage is dealt whether or not this creature was there to sacrifice.
fn sacrifice_a_forest_or_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let forest = effects::may_sacrifice(g, you, item.object, A_FOREST)?;
    if forest.permanents().iter().any(|&id| g.chars(id).supertypes.snow) {
        effects::gain_until_end_of_turn(g, item.object, item.object, Keyword::Trample);
    }
    if forest.is_empty() {
        g.sacrifice(you, &[item.object]);
        g.damage_together(&[(item.object, Target::Player(you), 7)]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            sacrifice_a_forest_or_this,
            "At the beginning of your upkeep, you may sacrifice a Forest. If you sacrifice a snow Forest this way, this creature gains trample until end of turn. If you don't sacrifice a Forest, sacrifice this creature and it deals 7 damage to you.",
        ),
        ability(
            TAP,
            fight::this_and_first_target_bite_each_other,
            "{T}: This creature deals damage equal to its power to another target creature. That creature deals damage equal to its power to this creature.",
        )
        .targets(&[targets::OTHER_CREATURE]),
    ],
    ..oracle::GARGANTUAN_GORILLA
};
