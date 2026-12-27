use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Protection from spells and from permanents that were cast this turn" (CR 702.16a, 702.16g): from every spell, and from every
/// permanent a spell cast this turn became. One put onto the battlefield otherwise, or cast in an earlier turn, is no such source.
fn protection(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.protection_spells = true;
    chars.protection_cast_this_turn = true;
}

/// "Sacrifice all creatures you control" (CR 608.2c, 701.21a): together, those there as the ability resolves.
fn sacrifice_all_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    g.sacrifice(item.controller, &creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CAST_THIS_SPELL,
            effects::gain_control_of_all_target_player_controls::<{ triggers::types::CREATURE }>,
            "When you cast this spell, gain control of all creatures target player controls.",
        )
        .targets(&[targets::PLAYER]),
        triggered(triggers::THIS_LEAVES, sacrifice_all_creatures, "When Emrakul leaves the battlefield, sacrifice all creatures you control."),
    ],
    statics: &[static_ability(Layer::Ability, statics::itself, protection, "Protection from spells and from permanents that were cast this turn")],
    keywords: Keywords::of(&[Keyword::Flying]),
    // "Madness\u{2014}Pay six {C}." (CR 702.35a)
    madness: Some(mana("{C}{C}{C}{C}{C}{C}")),
    ..oracle::EMRAKUL_THE_WORLD_ANEW
};
