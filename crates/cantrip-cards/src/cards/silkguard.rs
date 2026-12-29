use cantrip_api::*;
use cantrip_mechanics::{effects, modified, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each of up to X target creatures you control. Auras, Equipment, and modified creatures you control
/// gain hexproof until end of turn." (CR 122.1, 601.2c, 700.9, 611.2c): the counters first, so a creature that got one is
/// modified when the second sentence asks; the permanents are those there as that sentence is carried out, each once though it
/// be two of the three (an Equipment that is a modified creature).
fn counters_then_hexproof(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_each_target(g, item)?;
    g.end_sentence();
    let protected: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.has_subtype(Subtype::Aura)
                || chars.has_subtype(Subtype::Equipment)
                || (chars.is(CardType::Creature) && modified::is_modified(g, id))
        })
        .collect();
    instruction(g, |g| {
        for id in protected {
            effects::gain_hexproof_until_end_of_turn(g, item.object, id);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL.between(0, TargetSpec::COUNTED)], counters_then_hexproof),
    ..oracle::SILKGUARD
};
