use cantrip_api::*;
use cantrip_mechanics::statics::{other_of_subtype_you_control, plus_pt};
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

/// "All Zombies gain menace until end of turn." (CR 611.2c, 702.111): every Zombie permanent, whoever controls it, as the
/// ability resolves, and none that becomes one or arrives later. "Zombies" is read through this card's words (CR 612.2).
fn all_zombies_gain_menace(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let zombie = g.words(item.object).subtype(Subtype::Zombie);
    let zombies: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).has_subtype(zombie)).collect();
    instruction(g, |g| {
        for id in zombies {
            effects::gain_until_end_of_turn(g, item.object, id, Keyword::Menace);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, other_of_subtype_you_control::<{ lands::sub(Subtype::Zombie) }>, plus_pt::<1, 1>, "Other Zombies you control get +1/+1.")],
    abilities: &[ability(cost("{1}{B}, {T}"), all_zombies_gain_menace, "{1}{B}, {T}: All Zombies gain menace until end of turn.")],
    ..oracle::LORD_OF_THE_ACCURSED
};
