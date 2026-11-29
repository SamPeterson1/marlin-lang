structs
    - plain data

every public-facing interface of a struct is some contract

contracts
    mathematical model of an object
    described in code by functions
    functions have pre and post conditions that act on the mathematical model
    if a pre condition is not satisfied, then it is not callable and will result in compiler error

memory safety:
    using a reference must prove it is valid

two major types of variables:
    contract (behavior) or
    struct (data)

function call:
contract.func(arg1, arg2)@struct

type classes:
    define contract type classes based on which data they act on 
    OR 
    define struct type classes based on which contracts they accept

    - these type classes can end up being defined recursively i.e define a struct type class T something that is acted on by contracts A and B, then define contract class C as something that can act on type class T and struct Q. not sure if this is useful but i don't see a reason to restrict it yet

    version of generics, describes some critera of types implementing contracts
    introduce some metaprogramming to "downcast" type classes
        - this downcasting can be either runtime (more like enums) or compile time (more like generics)
        - it is up to the compiler to make this decision
    - this "downcasting" has to be exhaustive relative to a proof that the compiler can make about the possible range of types.
