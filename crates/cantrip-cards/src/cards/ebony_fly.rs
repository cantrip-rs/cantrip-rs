use cantrip_api::*;
use cantrip_mechanics::effects::{self, ask_may};
use cantrip_mechanics::{animate, mana, targets, triggers::THIS_ATTACKS, Animation};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("EbonyFlyAnimate", "have it become an X/X Insect artifact creature with flying?", "X is the result just rolled  ·  until end of turn", "Animate it", "Don't");

/// "Roll a d6. Until end of turn, you may have this artifact become an X/X Insect artifact creature with flying, where X is the
/// result." (CR 706.2, 205.1b): asked once the result is known. A result below 0 is used as it is: the effect sets power and
/// toughness to it (CR 107.1b).
fn roll_and_may_animate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.roll_die(item.controller, 6).result;
    if g.is_on_battlefield(item.object) && ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        let insect = g.words(item.object).subtype(Subtype::Insect);
        let form = Animation {
            power: x,
            toughness: x,
            colors: None,
            types: TypeSet::of(&[CardType::Artifact]),
            subtypes: &[insect],
            all_creature_types: false,
            replaces_creature_types: true,
            keywords: Keywords::of(&[Keyword::Flying]),
            ability: None,
        };
        animate(g, item.object, item.object, &form, Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{4}"),
            roll_and_may_animate,
            "{4}: Roll a d6. Until end of turn, you may have this artifact become an X/X Insect artifact creature with flying, where X is the result.",
        ),
        triggered(THIS_ATTACKS, effects::first_target_gains_flying, "Whenever this artifact attacks, another target attacking creature gains flying until end of turn.")
            .targets(&[targets::ANOTHER_ATTACKING_CREATURE]),
    ],
    ..oracle::EBONY_FLY
};
