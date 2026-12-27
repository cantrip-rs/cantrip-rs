use cantrip_api::*;
use cantrip_mechanics::{animate, targets, triggers, Animation};
use cantrip_oracle as oracle;

/// "Up to three target lands you control each become 2/2 Warrior creatures until end of turn. They're still lands." (CR 613.1d, 613.4b):
/// one instruction over every target still legal (CR 608.2b), naming no colors, so each land keeps its own.
fn targeted_lands_become_2_2_warriors_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let warrior = g.words(item.object).subtype(Subtype::Warrior);
    g.one_instruction(&mut |g| {
        for land in targets::legal_objects(g, item) {
            let animation = Animation {
                power: 2,
                toughness: 2,
                colors: None,
                types: TypeSet::NONE,
                subtypes: &[warrior],
                all_creature_types: false,
                replaces_creature_types: false,
                keywords: Keywords::NONE,
                ability: None,
            };
            animate(g, item.object, land, &animation, Duration::EndOfTurn);
        }
        Ok(())
    })
}

/// "Heroic — Whenever you cast a spell that targets Anthousa, up to three target lands you control each become 2/2 Warrior
/// creatures until end of turn. They're still lands." (CR 603.2, 601.2c, 613.1d). The targets are chosen as the trigger goes
/// on the stack; zero is allowed.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        targeted_lands_become_2_2_warriors_until_end_of_turn,
        "Heroic \u{2014} Whenever you cast a spell that targets Anthousa, up to three target lands you control each become 2/2 Warrior creatures until end of turn. They're still lands.",
    )
    .targets(&[targets::LAND_YOU_CONTROL.between(0, 3)])],
    ..oracle::ANTHOUSA_SETESSAN_HERO
};
