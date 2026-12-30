use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You get X {E}, then you may pay any amount of {E}. Destroy each artifact, creature, and enchantment with mana value less
/// than or equal to the amount of {E} paid this way." (CR 107.14, 608.2c, 701.8a): the energy already held can be paid too, and
/// paying none destroys what has mana value 0 (the rulings). The destruction is one event.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.change_energy(item.controller, item.x as i32);
    g.end_sentence();
    let paid = effects::pay_any_energy(g, item)?;
    g.end_sentence();
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let chars = g.chars(id);
            (chars.is(CardType::Artifact) || chars.is(CardType::Creature) || chars.is(CardType::Enchantment)) && g.mana_value(id) <= paid
        })
        .collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::WRATH_OF_THE_SKIES };
