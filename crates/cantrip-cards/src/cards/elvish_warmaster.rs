use cantrip_api::*;
use cantrip_mechanics::{effects, lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "Elves you control get +2/+2 and gain deathtouch until end of turn." (CR 205.3, 611.2c): the Elves its controller controls as
/// the ability resolves, this creature among them while it is still one, and none that enters or becomes an Elf later (the
/// card's ruling), each getting +2/+2 and deathtouch as one instruction. "Elves" is a word of this card's text, read through it
/// (CR 612.2).
fn pump_elves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        for id in effects::subtype_you_control_get(g, item, Subtype::Elf, 2, 2) {
            effects::gain_until_end_of_turn(g, item.object, id, Keyword::Deathtouch);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever one or more other Elves you control enter" (CR 603.6a, 603.2c): a permanent other than this one, under your
        // control as it entered, that is an Elf (a token or a changeling too); the Elves of one batch trigger it once, and "this
        // ability triggers only once each turn" lets this object trigger it no more than once in a turn, whatever becomes of
        // that trigger (the rulings) - so the Elf Warrior it makes does not trigger it again.
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Elf) }>),
            tokens::create_an_elf_warrior,
            "Whenever one or more other Elves you control enter, create a 1/1 green Elf Warrior creature token. This ability triggers only once each turn.",
        )
        .triggers_each_turn(1)
        .once_per_batch(),
        ability(cost("{5}{G}{G}"), pump_elves, "{5}{G}{G}: Elves you control get +2/+2 and gain deathtouch until end of turn."),
    ],
    ..oracle::ELVISH_WARMASTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELF_WARRIOR];
