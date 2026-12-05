//! What the AI player pays with (`cantrip_ai::pay::pay`): the mana abilities it taps for a cost, from a scenario's
//! position. A land whose abilities name no mana of their own (each of Plateau's two "{T}: Add {R}" and "{T}: Add {W}")
//! is judged by what its ability adds, and the colored symbols owed are matched to sources first, so that a dual land is
//! not tapped for the color the basic land beside it could pay.

use cantrip_ai::pay;
use cantrip_engine::*;
use cantrip_script::GameScript;

const SCRIPT: &str = "\
[Bot1 Deck]
Plateau
Mountain
Hardened Academic
Mountain
Mountain
Mountain
Mountain
Mountain
Mountain
Mountain

[Bot2 Deck]
Island x10

[Actions]
Bot1.Hand.Plateau.Play
[T3 Bot1.Main1]
Bot1.Hand.Mountain.Play
";

/// Pays for the spell `pay` is asked to, answer by answer: whether the spell got onto the stack.
fn cast_and_pay(game: &mut Game, spell: &str) -> bool {
    let request = game.pending().cloned().expect("a request");
    let RequestKind::Priority { options } = &request.kind else {
        panic!("not priority: {request:?}")
    };
    let cast = options
        .iter()
        .find(|o| {
            o.kind == ActionKind::CastSpell && o.source.is_some_and(|s| game.name(s) == spell)
        })
        .expect("the spell is offered");
    game.answer(request.id, request.player, Answer::Act(Action::of(cast)))
        .expect("the cast is taken");
    for _ in 0..20 {
        let Some(request) = game.pending().cloned() else {
            return false;
        };
        match &request.kind {
            RequestKind::PayCosts { .. } => {
                let answer = pay::pay(game, &request, None).expect("pay answers the payment");
                if let Answer::Act(a) = &answer {
                    assert_ne!(
                        a.kind,
                        ActionKind::CancelCasting,
                        "the payment was cancelled"
                    );
                }
                game.answer(request.id, request.player, answer)
                    .expect("the payment is taken");
            }
            _ => {
                return game
                    .state
                    .stack
                    .iter()
                    .any(|item| game.name(item.object) == spell);
            }
        }
    }
    false
}

/// `cast_and_pay` with `follow` as what the plan wants to pay for next (`pay::FollowUps`).
fn cast_and_pay_planning(game: &mut Game, spell: &str, follow: &[(ManaCost, f32)]) -> bool {
    let player = game.pending().expect("a request").player;
    pay::with_follow_ups(player, follow, || cast_and_pay(game, spell))
}

/// The game a script (named `name`) plays to.
fn played(script: &str, name: &str) -> Game {
    let script = GameScript::parse(script, name).unwrap();
    cantrip_script::run(&script).unwrap_or_else(|f| panic!("{f:?}")).game
}

/// Whether Bot1's permanent `name` (its first copy) is tapped.
fn tapped(game: &Game, name: &str) -> bool {
    let id = *game
        .state
        .battlefield()
        .iter()
        .find(|&&id| game.name(id) == name)
        .unwrap_or_else(|| panic!("{name} is not on the battlefield"));
    game.state.obj(id).tapped
}

/// How many of the permanents on the battlefield are named `name`.
fn on_battlefield(game: &Game, name: &str) -> usize {
    game.state.battlefield().iter().filter(|&&id| game.name(id) == name).count()
}

/// Gaea's Cradle adds {G} for each creature its controller has, a yield its ability does not state (CR 106.7): with Elvish
/// Mystic and Llanowar Elves it adds {G}{G}, all that pays Sylvan Caryatid's {1}{G} (the summoning-sick Elves can't tap,
/// and Elvish Mystic alone is one mana). The autotapper judges it by what the engine works out it adds, and pays.
#[test]
fn gaeas_cradle_is_judged_by_what_it_adds_now() {
    let mut game = played(
        "\
[Bot1 Deck]
Forest
Elvish Mystic
Llanowar Elves
Gaea's Cradle
Sylvan Caryatid
Forest x10

[Bot2 Deck]
Island x18

[Actions]
Bot1.Hand.Forest.Play
Bot1.Battlefield.Forest.Activate
Bot1.Hand.Elvish Mystic.Cast
[T3 Bot1.Main1]
Bot1.Hand.Gaea's Cradle.Play
Bot1.Battlefield.Forest.Activate
Bot1.Hand.Llanowar Elves.Cast
",
        "pay-gaeas-cradle",
    );
    assert!(cast_and_pay(&mut game, "Sylvan Caryatid"), "Sylvan Caryatid was not paid for with Gaea's Cradle");
    assert!(tapped(&game, "Gaea's Cradle"), "Gaea's Cradle paid");
    assert!(!tapped(&game, "Elvish Mystic"), "Gaea's Cradle's two mana paid it all: Elvish Mystic was not needed");
}

/// Phyrexian Tower's "{T}, Sacrifice a creature: Add {B}{B}" chooses its creature as it is activated (the engine takes it as
/// the activation's target): the only black mana for Dark Ritual, it is activated sacrificing the creature that costs the
/// least - Llanowar Elves, not Grizzly Bears.
#[test]
fn phyrexian_tower_sacrifices_the_cheapest_creature_where_nothing_else_pays() {
    let mut game = played(
        "\
[Bot1 Deck]
Forest
Llanowar Elves
Phyrexian Tower
Grizzly Bears
Dark Ritual
Forest x10

[Bot2 Deck]
Island x18

[Actions]
Bot1.Hand.Forest.Play
Bot1.Battlefield.Forest.Activate
Bot1.Hand.Llanowar Elves.Cast
[T3 Bot1.Main1]
Bot1.Hand.Phyrexian Tower.Play
Bot1.Battlefield.Forest.Activate
Bot1.Battlefield.Llanowar Elves.Activate
Bot1.Hand.Grizzly Bears.Cast
",
        "pay-phyrexian-tower",
    );
    assert!(cast_and_pay(&mut game, "Dark Ritual"), "Dark Ritual was not paid for with Phyrexian Tower");
    assert!(tapped(&game, "Phyrexian Tower"), "Phyrexian Tower paid");
    assert_eq!(on_battlefield(&game, "Llanowar Elves"), 0, "Llanowar Elves was sacrificed");
    assert_eq!(on_battlefield(&game, "Grizzly Bears"), 1, "Grizzly Bears was kept");
}

/// Where plain lands pay, neither is touched: Phyrexian Tower sacrifices no creature for Dark Ritual's {B} that a Swamp
/// pays, and Gaea's Cradle (two creatures: {G}{G}) is not spent on a Llanowar Elves a Forest pays.
#[test]
fn plain_lands_pay_before_a_sacrifice_or_a_variable_yield() {
    let mut game = played(
        "\
[Bot1 Deck]
Forest
Llanowar Elves
Swamp
Llanowar Elves
Phyrexian Tower
Gaea's Cradle
Dark Ritual
Llanowar Elves
Forest x10

[Bot2 Deck]
Island x18

[Actions]
Bot1.Hand.Forest.Play
Bot1.Battlefield.Forest.Activate
Bot1.Hand.Llanowar Elves.Cast
[T3 Bot1.Main1]
Bot1.Hand.Swamp.Play
Bot1.Battlefield.Forest.Activate
Bot1.Hand.Llanowar Elves.Cast
[T5 Bot1.Main1]
Bot1.Hand.Phyrexian Tower.Play
[T7 Bot1.Main1]
Bot1.Hand.Gaea's Cradle.Play
",
        "pay-plain-lands-first",
    );
    assert!(cast_and_pay(&mut game, "Llanowar Elves"), "Llanowar Elves was not paid for");
    assert!(tapped(&game, "Forest"), "the Forest paid Llanowar Elves");
    assert!(!tapped(&game, "Gaea's Cradle"), "Gaea's Cradle's {{G}}{{G}} was not wasted on {{G}}");
    assert!(cast_and_pay(&mut game, "Dark Ritual"), "Dark Ritual was not paid for");
    assert!(tapped(&game, "Swamp"), "the Swamp paid Dark Ritual");
    assert!(!tapped(&game, "Phyrexian Tower"), "Phyrexian Tower was not activated");
    // The third Llanowar Elves is still on the stack beneath Dark Ritual.
    assert_eq!(on_battlefield(&game, "Llanowar Elves"), 2, "no creature was sacrificed");
}

/// A sacrifice is a last resort however many ways there are to pay: with seven Forests, a Swamp and Phyrexian Tower, Feral
/// Abomination's {5}{B} has more ways through the Tower's {B}{B} (one source fewer) than `payments` lists, and only those
/// keep the Swamp open for the {B} the plan wants next. Still the Swamp, the Tower's {C} or a Forest, and Forests pay it,
/// and Grizzly Bears is not sacrificed.
#[test]
fn a_sacrifice_is_a_last_resort_among_many_ways() {
    let mut game = played(
        "\
[Bot1 Deck]
Forest
Forest
Grizzly Bears
Forest
Forest
Swamp
Feral Abomination
Forest
Forest
Forest
Phyrexian Tower
Forest x10

[Bot2 Deck]
Island x30

[Actions]
Bot1.Hand.Forest.Play
[T3 Bot1.Main1]
Bot1.Hand.Forest.Play
Bot1.Hand.Grizzly Bears.Cast
Bot1.Battlefield.Forest#1.Activate
Bot1.Battlefield.Forest#2.Activate
[T5 Bot1.Main1]
Bot1.Hand.Forest.Play
[T7 Bot1.Main1]
Bot1.Hand.Forest.Play
[T9 Bot1.Main1]
Bot1.Hand.Swamp.Play
[T11 Bot1.Main1]
Bot1.Hand.Forest.Play
[T13 Bot1.Main1]
Bot1.Hand.Forest.Play
[T15 Bot1.Main1]
Bot1.Hand.Forest.Play
[T17 Bot1.Main1]
Bot1.Hand.Phyrexian Tower.Play
",
        "pay-sacrifice-last-resort",
    );
    assert_eq!(on_battlefield(&game, "Forest"), 7);
    let black = ManaCost { symbols: [0, 0, 1, 0, 0, 0], ..ManaCost::ZERO };
    assert!(cast_and_pay_planning(&mut game, "Feral Abomination", &[(black, 1.0)]), "Feral Abomination was not paid for");
    assert_eq!(on_battlefield(&game, "Grizzly Bears"), 1, "Grizzly Bears was not sacrificed");
}

/// A permanent split in two sources (Phyrexian Tower's {C}, and its {B}{B} for a creature) is open only while neither is
/// used: two Forests pay for a second Grizzly Bears and keep the Tower's {B}{B} the plan wants next, where the Tower's {C}
/// and a Forest would leave nothing to make it.
#[test]
fn a_permanent_tapped_for_one_ability_keeps_none_of_its_other_open() {
    let mut game = played(
        "\
[Bot1 Deck]
Forest
Forest
Grizzly Bears
Phyrexian Tower
Grizzly Bears
Forest x10

[Bot2 Deck]
Island x18

[Actions]
Bot1.Hand.Forest.Play
[T3 Bot1.Main1]
Bot1.Hand.Forest.Play
Bot1.Hand.Grizzly Bears.Cast
Bot1.Battlefield.Forest#1.Activate
Bot1.Battlefield.Forest#2.Activate
[T5 Bot1.Main1]
Bot1.Hand.Phyrexian Tower.Play
",
        "pay-split-source-left-open",
    );
    let two_black = ManaCost { symbols: [0, 0, 2, 0, 0, 0], ..ManaCost::ZERO };
    assert!(cast_and_pay_planning(&mut game, "Grizzly Bears", &[(two_black, 1.0)]), "Grizzly Bears was not paid for");
    assert!(!tapped(&game, "Phyrexian Tower"), "the Forests paid, and Phyrexian Tower stays open for {{B}}{{B}}");
}

#[test]
fn a_dual_land_and_a_basic_pay_both_colors() {
    let script = GameScript::parse(SCRIPT, "pay-plateau").unwrap();
    let mut game = cantrip_script::run(&script)
        .unwrap_or_else(|f| panic!("{f:?}"))
        .game;
    assert!(
        cast_and_pay(&mut game, "Hardened Academic"),
        "Hardened Academic was not paid for with Plateau and a Mountain"
    );
}
