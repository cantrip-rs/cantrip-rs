use cantrip_api::*;
use cantrip_mechanics::triggers::{ward_life, THIS_ATTACKS};
use cantrip_mechanics::{effects, history, select};
use cantrip_oracle as oracle;

/// "Whenever The Meep attacks, you may sacrifice another creature. If you do, creatures you control have base power and toughness
/// X/X until end of turn, where X is the sacrificed creature's mana value." (CR 701.21a, 608.2c, 608.2h, 613.4b, 611.2c, 202.3.)
/// X is the mana value the creature last had on the battlefield. Each creature you control as it resolves gets a layer 7b setting
/// effect; a creature that enters later does not, and counters and pumps still add on top.
fn sacrifice_for_base_power_and_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&sacrificed) = effects::may_sacrifice(g, you, item.object, select::another_creature_permanents(select::up_to(1)))?.objects().first()
    else {
        return Ok(());
    };
    g.end_sentence();
    let x = history::mana_value_of_sacrificed_permanent(g, sacrificed) as i32;
    let creatures: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    // One instruction: every creature gets the same X at once.
    g.one_instruction(&mut |g| {
        for &id in &creatures {
            g.add_effect(item.object, id, EffectKind::SetPt(x, x), Duration::EndOfTurn);
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ward_life::<3>("Ward\u{2014}Pay 3 life. (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays 3 life.)"),
        triggered(
            THIS_ATTACKS,
            sacrifice_for_base_power_and_toughness,
            "Whenever The Meep attacks, you may sacrifice another creature. If you do, creatures you control have base power and toughness X/X until end of turn, where X is the sacrificed creature's mana value.",
        ),
    ],
    ..oracle::THE_MEEP
};
