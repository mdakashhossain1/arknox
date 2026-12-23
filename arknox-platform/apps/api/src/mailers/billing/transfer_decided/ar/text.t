مرحبًا ⁨{{name}}⁩،
{% if approved %}
في {{date}} أضفنا {{amount}} من تحويلك المصرفي (المرجع ⁨{{reference}}⁩) إلى رصيدك{% if project %} مقابل ⁨{{project}}⁩{% endif %}.

يُستخدم رصيدك لدفع فواتير Arknox.
{% else %}
في {{date}} لم نتمكن من قبول التحويل المصرفي بمبلغ {{amount}} (المرجع ⁨{{reference}}⁩){% if project %} مقابل ⁨{{project}}⁩{% endif %}.

السبب: ⁨{{reason}}⁩

لم يُضف أي مبلغ إلى حسابك. إذا كنت ترى أن هذا خطأ، فردّ على هذه الرسالة.
{% endif %}
التفاصيل في لوحتك:
{{link}}

فريق Arknox
