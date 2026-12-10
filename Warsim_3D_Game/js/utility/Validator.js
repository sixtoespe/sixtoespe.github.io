// same job as Validator.java: returns the number if it is good, or 0 if it is bad
class Validator {
    val(input, min, max) {
        const choice = Number.parseInt(input, 10);
        if (Number.isNaN(choice) || choice < min || choice > max) {
            return 0;
        }
        return choice; // 1, 2 or 3
    } // val()
} // class
